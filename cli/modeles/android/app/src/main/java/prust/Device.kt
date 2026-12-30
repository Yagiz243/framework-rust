package prust

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.ActivityNotFoundException
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.location.Location
import android.location.LocationManager
import android.media.ExifInterface
import android.media.MediaRecorder
import android.net.Uri
import android.provider.OpenableColumns
import android.os.Build
import android.os.CancellationSignal
import android.os.SystemClock
import android.view.HapticFeedbackConstants
import androidx.activity.ComponentActivity
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.core.location.LocationManagerCompat
import java.io.File
import java.util.UUID
import org.json.JSONObject

// Les statuts que p-rust/src/device.rs comprend.
private const val OK = 200
private const val DENIED = 403
private const val CANCELLED = 499
private const val NOT_DECLARED = 501
private const val UNAVAILABLE = 503

/** Le fichier d'une photo, d'un son ou d'une vidéo. Le nom vient de Rust : on refuse tout ce qui n'est pas un identifiant. */
fun photoFile(context: Context, id: String): File {
    require(id.matches(Regex("[0-9a-f-]{36}(\\.[a-z0-9]{3,4})?"))) { "invalid file identifier" }
    return File(File(context.filesDir, "photos").apply { mkdirs() }, if ('.' in id) id else "$id.jpg")
}

/** Ce qui attend une réponse. Reste en mémoire si l'écran tourne pendant la prise de vue. */
private object Pending {
    var photo: Int? = null
    var video: Int? = null
    var permission: ((Boolean) -> Unit)? = null
    var install: Int? = null
}

/** Le message vocal en cours. */
private object Recording {
    var recorder: MediaRecorder? = null
    var name = ""
    var start = 0L
}

/** Les fonctions du téléphone. À créer dans `onCreate`. */
class Device(private val activity: ComponentActivity) {
    init {
        Call.context = activity.applicationContext
    }

    private val camera = activity.registerForActivityResult(ActivityResultContracts.TakePicture()) { taken ->
        keep(if (taken) Uri.fromFile(cameraFile()) else null)
    }
    private val gallery = activity.registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { keep(it) }
    private val videos = activity.registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { keepVideo(it) }
    private val files = activity.registerForActivityResult(ActivityResultContracts.GetContent()) { keepVideo(it) }
    private val permission =
        activity.registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { answers ->
            val next = Pending.permission
            Pending.permission = null
            next?.invoke(answers.values.any { it })
        }

    fun handle(id: Int, request: JSONObject) {
        try {
            when (request.getString("kind")) {
                "take_photo" -> photo(id) {
                    camera.launch(FileProvider.getUriForFile(activity, "${activity.packageName}.photos", cameraFile()))
                }
                "pick_photo" -> photo(id) {
                    gallery.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                }
                "pick_video" -> if (Pending.video != null) {
                    Bridge.reply(id, CANCELLED)
                } else {
                    Pending.video = id
                    videos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.VideoOnly))
                }
                "pick_file" -> if (Pending.video != null) {
                    Bridge.reply(id, CANCELLED)
                } else {
                    Pending.video = id
                    files.launch("*/*")
                }
                "record" -> allow(id, Manifest.permission.RECORD_AUDIO) { record(id) }
                "allow_microphone" -> allow(id, Manifest.permission.RECORD_AUDIO) { Bridge.reply(id, OK, "null".toByteArray()) }
                "stop_record" -> stopRecord(id)
                "cancel_record" -> {
                    endRecord()
                    if (Recording.name.isNotEmpty()) photoFile(activity, Recording.name).delete()
                }
                "subscribe_push" -> allowNotifications(id) {
                    Push.token(activity.applicationContext) { token ->
                        if (token == null) Bridge.reply(id, UNAVAILABLE) else Bridge.reply(id, OK, JSONObject.quote(token).toByteArray())
                    }
                }
                "delete_photo" -> photoFile(activity, request.getString("photo")).delete()
                "clear_files" -> {
                    // Un fichier tout juste arrivé peut encore servir.
                    val before = System.currentTimeMillis() - 60_000
                    val folder = File(activity.filesDir, "photos")
                    Bridge.background { folder.listFiles().orEmpty().filter { it.lastModified() < before }.forEach { it.delete() } }
                }
                "notify" -> notify(id, request)
                "cancel_notification" -> {
                    val number = request.getInt("notification")
                    activity.getSystemService(AlarmManager::class.java).cancel(reminder(activity, number, "", ""))
                    NotificationManagerCompat.from(activity).cancel(number)
                }
                "install" -> install(id, request.getString("url"))
                "locate" -> locate(id)
                "share" -> activity.startActivity(
                    Intent.createChooser(
                        Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, request.getString("text")),
                        null,
                    ),
                )
                "open" -> open(Uri.parse(request.getString("url")))
                "copy" -> activity.getSystemService(ClipboardManager::class.java)
                    .setPrimaryClip(ClipData.newPlainText("texte", request.getString("text")))
                "open_settings" -> activity.startActivity(
                    Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", activity.packageName, null)),
                )
                "vibrate" -> activity.window.decorView.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
            }
        } catch (e: ActivityNotFoundException) {
            // Aucune application installée ne sait le faire.
            Pending.photo = null
            Pending.video = null
            Bridge.reply(id, UNAVAILABLE)
        }
    }

    private fun open(uri: Uri) {
        val action = when (uri.scheme?.lowercase()) {
            "http", "https", "geo" -> Intent.ACTION_VIEW
            "tel" -> Intent.ACTION_DIAL
            "sms", "mailto" -> Intent.ACTION_SENDTO
            else -> return
        }
        activity.startActivity(Intent(action, uri))
    }

    // Photos

    private fun cameraFile() = File(File(activity.cacheDir, "camera").apply { mkdirs() }, "photo.jpg")

    private fun photo(id: Int, launch: () -> Unit) {
        if (Pending.photo != null) {
            Bridge.reply(id, CANCELLED)
            return
        }
        Pending.photo = id
        launch()
    }

    /** Sans numéro : Android avait fermé l'application pendant le choix. Rust ne se souvient plus de la demande. */
    private fun answer(id: Int?, status: Int, body: ByteArray = ByteArray(0)) {
        if (id != null) Bridge.reply(id, status, body) else if (status == OK) Bridge.picked(body)
    }

    /** Copie la photo dans l'application : à l'endroit, réduite, et sans ses informations cachées. */
    private fun keep(uri: Uri?) {
        val id = Pending.photo
        Pending.photo = null
        if (uri == null) return answer(id, CANCELLED)
        val app = activity.applicationContext
        Bridge.background {
            val name = UUID.randomUUID().toString()
            val saved = try {
                resize(app, uri, photoFile(app, name))
            } catch (e: Exception) {
                false
            } catch (e: OutOfMemoryError) {
                false
            }
            File(app.cacheDir, "camera/photo.jpg").delete()
            Bridge.onMain {
                if (saved) answer(id, OK, JSONObject().put("id", name).toString().toByteArray()) else answer(id, UNAVAILABLE)
            }
        }
    }

    private fun resize(app: Context, uri: Uri, target: File): Boolean {
        fun <T> read(use: (java.io.InputStream) -> T): T = app.contentResolver.openInputStream(uri)!!.use(use)
        val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        read { BitmapFactory.decodeStream(it, null, size) }
        val largest = maxOf(size.outWidth, size.outHeight)
        if (largest <= 0) return false
        val options = BitmapFactory.Options().apply {
            inSampleSize = 1
            while (largest / (inSampleSize * 2) >= 1280) inSampleSize *= 2
        }
        val bitmap = read { BitmapFactory.decodeStream(it, null, options) } ?: return false
        val orientation = try {
            read { ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, 1) }
        } catch (e: java.io.IOException) {
            1
        }
        val scale = minOf(1f, 1280f / maxOf(bitmap.width, bitmap.height))
        val matrix = Matrix().apply {
            postScale(scale, scale)
            when (orientation) {
                ExifInterface.ORIENTATION_ROTATE_90 -> postRotate(90f)
                ExifInterface.ORIENTATION_ROTATE_180 -> postRotate(180f)
                ExifInterface.ORIENTATION_ROTATE_270 -> postRotate(270f)
            }
        }
        val result = Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matrix, true)
        return target.outputStream().use { result.compress(Bitmap.CompressFormat.JPEG, 85, it) }
    }

    // Sons et vidéos

    private fun media(name: String, mime: String, seconds: Long, title: String = "") =
        JSONObject().put("id", name).put("mime", mime).put("seconds", seconds).put("name", title)
            .put("size", photoFile(activity, name).length()).toString().toByteArray()

    /** Le nom d'un document choisi. */
    private fun title(uri: Uri): String = try {
        activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) it.getString(0) else null
        }.orEmpty()
    } catch (e: Exception) {
        ""
    }

    private fun keepVideo(uri: Uri?) {
        val id = Pending.video
        Pending.video = null
        if (uri == null) return answer(id, CANCELLED)
        val app = activity.applicationContext
        val type = app.contentResolver.getType(uri) ?: "application/octet-stream"
        val title = if (type.startsWith("video/")) "" else title(uri).ifEmpty { "document" }
        val (suffix, mime) = when {
            type == "video/quicktime" -> Pair("mov", type)
            type == "video/webm" -> Pair("webm", type)
            type.startsWith("video/") -> Pair("mp4", "video/mp4")
            else -> Pair(title.substringAfterLast('.', "").lowercase().takeIf { it.matches(Regex("[a-z0-9]{3,4}")) } ?: "bin", type)
        }
        val name = "${UUID.randomUUID()}.$suffix"
        Bridge.background {
            val saved = try {
                app.contentResolver.openInputStream(uri)!!.use { source ->
                    photoFile(app, name).outputStream().use { source.copyTo(it) }
                }
                true
            } catch (e: Exception) {
                false
            }
            Bridge.onMain { if (saved) answer(id, OK, media(name, mime, 0, title)) else answer(id, UNAVAILABLE) }
        }
    }

    @Suppress("DEPRECATION")
    private fun record(id: Int) {
        endRecord()
        Recording.name = "${UUID.randomUUID()}.m4a"
        val recorder = if (Build.VERSION.SDK_INT >= 31) MediaRecorder(activity) else MediaRecorder()
        try {
            recorder.setAudioSource(MediaRecorder.AudioSource.MIC)
            recorder.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
            recorder.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
            recorder.setAudioSamplingRate(44_100)
            recorder.setAudioEncodingBitRate(64_000)
            recorder.setOutputFile(photoFile(activity, Recording.name).path)
            recorder.prepare()
            recorder.start()
            Recording.recorder = recorder
            Recording.start = SystemClock.elapsedRealtime()
            Bridge.reply(id, OK, "null".toByteArray())
        } catch (e: Exception) {
            recorder.release()
            Bridge.reply(id, UNAVAILABLE)
        }
    }

    /** Arrête le micro. Faux si rien n'a été enregistré. */
    private fun endRecord(): Boolean {
        val recorder = Recording.recorder ?: return false
        Recording.recorder = null
        return try {
            recorder.stop()
            true
        } catch (e: RuntimeException) {
            false
        } finally {
            recorder.release()
        }
    }

    private fun stopRecord(id: Int) {
        val seconds = maxOf(1L, (SystemClock.elapsedRealtime() - Recording.start + 500) / 1000)
        if (endRecord()) Bridge.reply(id, OK, media(Recording.name, "audio/mp4", seconds)) else Bridge.reply(id, UNAVAILABLE)
    }

    // Autorisations

    private fun declared(name: String): Boolean {
        val info = activity.packageManager.getPackageInfo(activity.packageName, PackageManager.GET_PERMISSIONS)
        return info.requestedPermissions?.contains(name) == true
    }

    private fun granted(name: String) =
        ContextCompat.checkSelfPermission(activity, name) == PackageManager.PERMISSION_GRANTED

    /** Vérifie que l'une des autorisations est accordée, et la demande sinon. */
    private fun allow(id: Int, vararg names: String, then: () -> Unit) {
        when {
            names.none { declared(it) } -> Bridge.reply(id, NOT_DECLARED)
            names.any { granted(it) } -> then()
            Pending.permission != null -> Bridge.reply(id, CANCELLED)
            else -> {
                Pending.permission = { yes -> if (yes) then() else Bridge.reply(id, DENIED) }
                permission.launch(arrayOf(*names))
            }
        }
    }

    // Notifications

    private fun notify(id: Int, request: JSONObject) = allowNotifications(id) {
        val number = request.getInt("notification")
        val title = request.getString("title")
        val body = request.getString("body")
        val delay = request.getLong("delay")
        if (!NotificationManagerCompat.from(activity).areNotificationsEnabled()) {
            Bridge.reply(id, DENIED)
        } else {
            if (delay == 0L) {
                showNotification(activity, number, title, body)
            } else {
                activity.getSystemService(AlarmManager::class.java).setAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    System.currentTimeMillis() + delay * 1000,
                    reminder(activity, number, title, body),
                )
            }
            Bridge.reply(id, OK, "null".toByteArray())
        }
    }

    private fun allowNotifications(id: Int, then: () -> Unit) {
        // Avant Android 13, les notifications ne demandent pas d'autorisation.
        if (Build.VERSION.SDK_INT >= 33) allow(id, Manifest.permission.POST_NOTIFICATIONS, then = then) else then()
    }

    // Mise à jour de l'application

    private fun install(id: Int, url: String) {
        if (!declared(Manifest.permission.REQUEST_INSTALL_PACKAGES)) return Bridge.reply(id, NOT_DECLARED)
        if (!url.startsWith("https://")) return Bridge.reply(id, UNAVAILABLE)
        if (Pending.install != null) return Bridge.reply(id, CANCELLED)
        Pending.install = id
        val context = activity.applicationContext
        Bridge.background {
            val file = File(context.cacheDir, "update.apk")
            try {
                Network.download(url, file)
                val installer = context.packageManager.packageInstaller
                // Une installation abandonnée plus tôt ne prend plus de place.
                installer.mySessions.forEach { runCatching { installer.abandonSession(it.sessionId) } }
                val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
                // Android refuse alors le fichier d'une autre application.
                params.setAppPackageName(context.packageName)
                val number = installer.createSession(params)
                installer.openSession(number).use { session ->
                    session.openWrite("app", 0, file.length()).use { out ->
                        file.inputStream().use { it.copyTo(out) }
                        session.fsync(out)
                    }
                    // Android complète cet Intent avec le résultat : il doit pouvoir le changer.
                    val flags = PendingIntent.FLAG_UPDATE_CURRENT or if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                    session.commit(PendingIntent.getBroadcast(context, number, Intent(context, Installed::class.java), flags).intentSender)
                }
            } catch (e: Exception) {
                android.util.Log.w("PRust", "install", e)
                Bridge.onMain { installed(UNAVAILABLE) }
            } finally {
                file.delete()
            }
        }
    }

    /** Montre la question d'Android : installer cette mise à jour ? */
    fun confirm(question: Intent) = activity.startActivity(question)

    // Position

    @SuppressLint("MissingPermission")
    private fun locate(id: Int) = allow(
        id, Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION,
    ) {
        val manager = activity.getSystemService(LocationManager::class.java)
        val fine = granted(Manifest.permission.ACCESS_FINE_LOCATION)
        val provider = listOfNotNull(
            if (Build.VERSION.SDK_INT >= 31) LocationManager.FUSED_PROVIDER else null,
            if (fine) LocationManager.GPS_PROVIDER else null,
            LocationManager.NETWORK_PROVIDER,
        ).firstOrNull { it in manager.allProviders && manager.isProviderEnabled(it) }
        fun answer(place: Location?) {
            if (place == null) {
                Bridge.reply(id, UNAVAILABLE)
            } else {
                val json = JSONObject().put("latitude", place.latitude).put("longitude", place.longitude)
                    .put("accuracy", place.accuracy.toDouble())
                Bridge.reply(id, OK, json.toString().toByteArray())
            }
        }
        if (provider == null) {
            answer(null)
        } else {
            LocationManagerCompat.getCurrentLocation(
                manager, provider, null as CancellationSignal?, ContextCompat.getMainExecutor(activity),
            ) { answer(it ?: manager.getLastKnownLocation(provider)) }
        }
    }
}

private fun installed(status: Int) {
    val id = Pending.install ?: return
    Pending.install = null
    Bridge.reply(id, status, if (status == OK) "null".toByteArray() else ByteArray(0))
}

/** Android y dit où en est l'installation. */
class Installed : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val question = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)
                val device = Bridge.device
                if (question == null || device == null) installed(UNAVAILABLE) else device.confirm(question)
            }
            PackageInstaller.STATUS_SUCCESS -> installed(OK)
            PackageInstaller.STATUS_FAILURE_ABORTED -> installed(CANCELLED)
            else -> {
                android.util.Log.w("PRust", "install: ${intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)}")
                installed(UNAVAILABLE)
            }
        }
    }
}

private fun reminder(context: Context, id: Int, title: String, body: String): PendingIntent =
    PendingIntent.getBroadcast(
        context, id,
        Intent(context, Reminder::class.java).putExtra("id", id).putExtra("title", title).putExtra("body", body),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )

/** Android l'appelle à l'heure d'une notification prévue. */
class Reminder : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = showNotification(
        context, intent.getIntExtra("id", 0),
        intent.getStringExtra("title").orEmpty(), intent.getStringExtra("body").orEmpty(),
    )
}

/** Le canal de toutes les notifications. Le créer deux fois ne change rien. */
fun channel(context: Context) = NotificationManagerCompat.from(context).createNotificationChannel(
    NotificationChannel("general", "Notifications", NotificationManager.IMPORTANCE_HIGH),
)

@SuppressLint("MissingPermission")
private fun showNotification(context: Context, id: Int, title: String, body: String) {
    val manager = NotificationManagerCompat.from(context)
    if (!manager.areNotificationsEnabled()) return
    channel(context)
    val open = PendingIntent.getActivity(
        context, 0,
        Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
        PendingIntent.FLAG_IMMUTABLE,
    )
    manager.notify(
        id,
        NotificationCompat.Builder(context, "general").setSmallIcon(R.drawable.icon_notification)
            .setContentTitle(title).setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setContentIntent(open).setAutoCancel(true).build(),
    )
}
