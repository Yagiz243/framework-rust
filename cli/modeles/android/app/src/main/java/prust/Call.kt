package prust

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.media.Ringtone
import android.media.RingtoneManager
import android.media.ToneGenerator
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.os.VibrationEffect
import android.os.Vibrator
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import org.json.JSONArray
import org.json.JSONObject
import org.webrtc.AudioTrack
import org.webrtc.DataChannel
import org.webrtc.IceCandidate
import org.webrtc.MediaConstraints
import org.webrtc.MediaStream
import org.webrtc.PeerConnection
import org.webrtc.PeerConnectionFactory
import org.webrtc.SdpObserver
import org.webrtc.SessionDescription
import org.webrtc.audio.JavaAudioDeviceModule

/** Les appels vocaux. Statuts pour Rust : 1 on s'entend, 2 signal à transmettre, 3 perdu. */
@SuppressLint("StaticFieldLeak")
object Call {
    val KINDS = setOf("call", "call_signal", "mute_call", "call_speaker", "hang_up", "ring")

    /** Le contexte de l'application entière : il vit aussi longtemps qu'elle. */
    lateinit var context: Context

    private val factory by lazy {
        PeerConnectionFactory.initialize(PeerConnectionFactory.InitializationOptions.builder(context).createInitializationOptions())
        val sound = JavaAudioDeviceModule.builder(context).createAudioDeviceModule()
        PeerConnectionFactory.builder().setAudioDeviceModule(sound).createPeerConnectionFactory().also { sound.release() }
    }
    private val audio get() = context.getSystemService(AudioManager::class.java)
    private var line: Line? = null
    private var ear: PowerManager.WakeLock? = null

    fun handle(id: Int, request: JSONObject) {
        when (request.getString("kind")) {
            "call" -> {
                end()
                try {
                    line = Line(id, servers(request.getString("servers")))
                    begin()
                    if (request.getBoolean("offer")) line?.offer()
                } catch (e: Exception) {
                    android.util.Log.w("PRust", "call", e)
                    end()
                    Bridge.onMain { Bridge.reply(id, 3) }
                }
            }
            "call_signal" -> line?.receive(JSONObject(request.getString("text")))
            "mute_call" -> line?.track?.setEnabled(!request.getBoolean("on"))
            "call_speaker" -> speaker(request.getBoolean("on"))
            "hang_up" -> {
                Ringing.stop()
                end()
            }
            "ring" -> Ringing.play(request.getString("ring"))
        }
    }

    private fun servers(json: String): List<PeerConnection.IceServer> {
        val list = JSONArray(json)
        return List(list.length()) { i ->
            val server = list.getJSONObject(i)
            val urls = server.optJSONArray("urls")?.let { u -> List(u.length()) { u.getString(it) } } ?: listOf(server.getString("urls"))
            PeerConnection.IceServer.builder(urls)
                .setUsername(server.optString("username")).setPassword(server.optString("credential")).createIceServer()
        }
    }

    private fun begin() {
        Ringing.stop()
        audio.mode = AudioManager.MODE_IN_COMMUNICATION
        speaker(false)
        // Sans ce service, Android coupe le micro dès qu'on quitte l'application.
        ContextCompat.startForegroundService(context, Intent(context, CallService::class.java))
    }

    private fun end() {
        val old = line ?: return
        line = null
        old.close()
        ear?.let { if (it.isHeld) it.release() }
        ear = null
        if (Build.VERSION.SDK_INT >= 31) audio.clearCommunicationDevice()
        audio.mode = AudioManager.MODE_NORMAL
        context.stopService(Intent(context, CallService::class.java))
    }

    @Suppress("DEPRECATION")
    private fun speaker(on: Boolean) {
        if (line == null) return
        if (Build.VERSION.SDK_INT >= 31) {
            val loud = audio.availableCommunicationDevices.firstOrNull { it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER }
            if (on && loud != null) audio.setCommunicationDevice(loud) else audio.clearCommunicationDevice()
        } else {
            audio.isSpeakerphoneOn = on
        }
        // Contre l'oreille, l'écran s'éteint et ne touche plus rien.
        val power = context.getSystemService(PowerManager::class.java)
        val lock = ear ?: power.takeIf { it.isWakeLockLevelSupported(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK) }
            ?.newWakeLock(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK, "prust:call")?.apply { setReferenceCounted(false) } ?: return
        ear = lock
        if (on) lock.release() else lock.acquire(4 * 3600_000L)
    }

    fun channel(context: Context) {
        val calls = NotificationChannel("calls", say("Calls", "Appels"), NotificationManager.IMPORTANCE_HIGH).apply {
            setSound(
                RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE),
                AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE).build(),
            )
            enableVibration(true)
            vibrationPattern = longArrayOf(0, 900, 700, 900, 700, 900, 700, 900)
        }
        val current = NotificationChannel("call", say("Call in progress", "Appel en cours"), NotificationManager.IMPORTANCE_LOW)
        NotificationManagerCompat.from(context).createNotificationChannels(listOf(calls, current))
    }

    /** La liaison avec l'autre téléphone. Tout se passe sur le fil principal. */
    private class Line(private val id: Int, servers: List<PeerConnection.IceServer>) : PeerConnection.Observer {
        private val pc: PeerConnection
        private val source = factory.createAudioSource(MediaConstraints())
        val track: AudioTrack = factory.createAudioTrack("voice", source)
        private val early = ArrayList<IceCandidate>()
        private var described = false

        init {
            val config = PeerConnection.RTCConfiguration(servers).apply {
                sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
                // Suit le téléphone quand il passe du Wi-Fi aux données mobiles.
                continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_CONTINUALLY
            }
            pc = factory.createPeerConnection(config, this) ?: error("no connection")
            pc.addTrack(track, listOf("voice"))
        }

        private fun main(work: () -> Unit) = Bridge.onMain { if (line === this) work() }

        private fun send(signal: JSONObject) = main { Bridge.reply(id, 2, signal.toString().toByteArray()) }

        private fun lost(reason: String?) = main {
            android.util.Log.w("PRust", "call: $reason")
            end()
            Bridge.reply(id, 3)
        }

        fun offer() = pc.createOffer(Step { describe(it) }, MediaConstraints())

        /** Garde ma description, puis l'envoie à l'autre. */
        private fun describe(mine: SessionDescription?) = main {
            pc.setLocalDescription(Step { send(JSONObject().put("type", mine!!.type.canonicalForm()).put("sdp", mine.description)) }, mine)
        }

        fun receive(signal: JSONObject) {
            if (signal.has("sdp")) {
                val type = SessionDescription.Type.fromCanonicalForm(signal.getString("type"))
                pc.setRemoteDescription(Step {
                    main {
                        described = true
                        early.forEach(pc::addIceCandidate)
                        early.clear()
                        if (type == SessionDescription.Type.OFFER) pc.createAnswer(Step { describe(it) }, MediaConstraints())
                    }
                }, SessionDescription(type, signal.getString("sdp")))
            } else if (signal.has("candidate")) {
                val candidate = IceCandidate(signal.optString("sdpMid"), signal.optInt("sdpMLineIndex"), signal.getString("candidate"))
                if (described) pc.addIceCandidate(candidate) else early.add(candidate)
            }
        }

        fun close() {
            pc.dispose()
            track.dispose()
            source.dispose()
        }

        override fun onIceCandidate(c: IceCandidate) =
            send(JSONObject().put("candidate", c.sdp).put("sdpMid", c.sdpMid).put("sdpMLineIndex", c.sdpMLineIndex))

        override fun onConnectionChange(state: PeerConnection.PeerConnectionState) = when (state) {
            PeerConnection.PeerConnectionState.CONNECTED -> main { Bridge.reply(id, 1) }
            PeerConnection.PeerConnectionState.FAILED -> lost("no path to the other phone")
            else -> Unit
        }

        override fun onSignalingChange(state: PeerConnection.SignalingState?) = Unit
        override fun onIceConnectionChange(state: PeerConnection.IceConnectionState?) = Unit
        override fun onIceConnectionReceivingChange(receiving: Boolean) = Unit
        override fun onIceGatheringChange(state: PeerConnection.IceGatheringState?) = Unit
        override fun onIceCandidatesRemoved(candidates: Array<out IceCandidate>?) = Unit
        override fun onAddStream(stream: MediaStream?) = Unit
        override fun onRemoveStream(stream: MediaStream?) = Unit
        override fun onDataChannel(channel: DataChannel?) = Unit
        override fun onRenegotiationNeeded() = Unit

        /** Une étape de la mise en relation : elle réussit, ou l'appel est perdu. */
        private inner class Step(private val done: (SessionDescription?) -> Unit) : SdpObserver {
            override fun onCreateSuccess(description: SessionDescription?) = done(description)
            override fun onSetSuccess() = done(null)
            override fun onCreateFailure(reason: String?) = lost(reason)
            override fun onSetFailure(reason: String?) = lost(reason)
        }
    }

    /** La sonnerie de celui qu'on appelle, et la tonalité de celui qui appelle. */
    private object Ringing {
        private var bell: Ringtone? = null
        private var tone: ToneGenerator? = null

        fun play(kind: String) {
            stop()
            if (kind == "outgoing") {
                // Quelques téléphones n'ont plus de canal libre : l'appel continue sans tonalité.
                tone = try {
                    ToneGenerator(AudioManager.STREAM_VOICE_CALL, 60).apply { startTone(ToneGenerator.TONE_SUP_RINGTONE) }
                } catch (e: RuntimeException) {
                    null
                }
            } else if (kind == "incoming") {
                bell = RingtoneManager.getRingtone(context, RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE))?.apply {
                    if (Build.VERSION.SDK_INT >= 28) isLooping = true
                    play()
                }
                if (audio.ringerMode != AudioManager.RINGER_MODE_SILENT) {
                    vibrator.vibrate(VibrationEffect.createWaveform(longArrayOf(0, 900, 1100), 0))
                }
            }
        }

        fun stop() {
            bell?.stop()
            bell = null
            tone?.release()
            tone = null
            vibrator.cancel()
        }

        @Suppress("DEPRECATION")
        private val vibrator get() = context.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
    }
}

/** Garde le micro ouvert pendant l'appel, avec la notification qu'Android demande. */
class CallService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        Call.channel(this)
        val open = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP), PendingIntent.FLAG_IMMUTABLE,
        )
        val notification: Notification = NotificationCompat.Builder(this, "call").setSmallIcon(R.drawable.icon_notification)
            .setContentTitle(say("Call in progress", "Appel en cours")).setContentIntent(open).setOngoing(true)
            .setCategory(NotificationCompat.CATEGORY_CALL).build()
        try {
            if (Build.VERSION.SDK_INT >= 30) startForeground(7001, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE)
            else startForeground(7001, notification)
        } catch (e: Exception) {
            // Refusé si l'application n'est plus à l'écran : l'appel continue tant qu'elle reste ouverte.
            android.util.Log.w("PRust", "call service", e)
            stopSelf()
        }
        return START_NOT_STICKY
    }
}
