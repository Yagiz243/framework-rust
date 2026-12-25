package prust

import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors
import org.json.JSONArray
import org.json.JSONObject

/** Les fonctions de p-rust/src/jni.rs. À appeler seulement depuis le fil principal. */
object Native {
    init { System.loadLibrary("app") }

    @JvmStatic external fun state(): ByteArray
    @JvmStatic external fun saved(): ByteArray
    @JvmStatic external fun click(id: Int)
    @JvmStatic external fun input(id: Int, text: ByteArray)
    @JvmStatic external fun load(text: ByteArray)
    @JvmStatic external fun start()
    @JvmStatic external fun requests(): ByteArray
    @JvmStatic external fun response(id: Int, status: Int, body: ByteArray)
}

/** L'écran décrit par Rust, que Compose observe. */
object Bridge {
    var state by mutableStateOf(JSONObject())
        private set
    private var last = ""
    private var context: Context? = null

    fun start(app: Context) {
        if (context != null) return
        context = app
        prefs(app).getString("saved", null)?.let {
            last = it
            Native.load(it.toByteArray())
        }
        Native.start()
        refresh()
    }

    fun click(id: Int?) {
        if (id == null) return
        Native.click(id)
        refresh()
    }

    fun input(id: Int?, text: String) {
        if (id == null) return
        Native.input(id, text.toByteArray())
        refresh()
    }

    private fun refresh() {
        state = JSONObject(String(Native.state()))
        val saved = String(Native.saved())
        if (saved.isNotEmpty() && saved != last) {
            last = saved
            context?.let { prefs(it).edit().putString("saved", saved).apply() }
        }
        send()
    }

    private val network = Executors.newFixedThreadPool(4)
    private val main = Handler(Looper.getMainLooper())

    /** L'activité à l'écran : elle seule peut ouvrir l'appareil photo ou demander une autorisation. */
    var device: Device? = null

    fun background(work: () -> Unit) = network.execute(work)

    fun onMain(work: () -> Unit) {
        main.post(work)
    }

    fun reply(id: Int, status: Int, body: ByteArray = ByteArray(0)) {
        Native.response(id, status, body)
        refresh()
    }

    /** Envoie les requêtes préparées par Rust, hors du fil principal. */
    private fun send() {
        val requests = JSONArray(String(Native.requests()))
        for (i in 0 until requests.length()) {
            val request = requests.getJSONObject(i)
            val id = request.getInt("id")
            val kind = request.getString("kind")
            if (kind == "wait") {
                main.postDelayed({ reply(id, 200) }, request.getLong("delay"))
                continue
            }
            if (kind == "connect" || kind == "emit" || kind == "disconnect") {
                Live.handle(id, request)
                continue
            }
            if (kind != "http") {
                device?.handle(id, request) ?: reply(id, 503)
                continue
            }
            network.execute {
                val (status, body) = try {
                    fetch(request)
                } catch (e: Exception) {
                    Pair(0, ByteArray(0))
                }
                main.post { reply(id, status, body) }
            }
        }
    }

    private fun fetch(request: JSONObject): Pair<Int, ByteArray> {
        val connection = URL(request.getString("url")).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = request.getString("method")
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            val headers = request.getJSONArray("headers")
            for (i in 0 until headers.length()) {
                val header = headers.getJSONArray(i)
                connection.setRequestProperty(header.getString(0), header.getString(1))
            }
            if (!request.isNull("photo")) {
                val photo = photoFile(context!!, request.getString("photo"))
                connection.doOutput = true
                connection.setFixedLengthStreamingMode(photo.length())
                connection.outputStream.use { out -> photo.inputStream().use { it.copyTo(out) } }
            } else if (!request.isNull("body")) {
                connection.doOutput = true
                connection.outputStream.use { it.write(request.getString("body").toByteArray()) }
            }
            val status = connection.responseCode
            val stream = if (status >= 400) connection.errorStream else connection.inputStream
            return Pair(status, stream?.use { it.readBytes() } ?: ByteArray(0))
        } finally {
            connection.disconnect()
        }
    }

    private fun prefs(c: Context) = c.getSharedPreferences("rust", Context.MODE_PRIVATE)
}
