package prust

import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.util.concurrent.Executors
import okhttp3.MediaType.Companion.toMediaTypeOrNull
import okhttp3.Request
import okhttp3.RequestBody.Companion.asRequestBody
import okhttp3.RequestBody.Companion.toRequestBody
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
                    // La raison, pour aider à comprendre.
                    Pair(0, Network.describe(e).toByteArray())
                }
                main.post { reply(id, status, body) }
            }
        }
    }

    private fun fetch(request: JSONObject): Pair<Int, ByteArray> {
        val builder = Request.Builder().url(request.getString("url"))
        val headers = request.getJSONArray("headers")
        var type: String? = null
        for (i in 0 until headers.length()) {
            val header = headers.getJSONArray(i)
            if (header.getString(0).equals("Content-Type", true)) type = header.getString(1)
            builder.header(header.getString(0), header.getString(1))
        }
        val method = request.getString("method")
        val media = type?.toMediaTypeOrNull()
        val body = when {
            !request.isNull("photo") -> photoFile(context!!, request.getString("photo")).asRequestBody(media)
            !request.isNull("body") -> request.getString("body").toByteArray().toRequestBody(media)
            method == "POST" || method == "PUT" -> ByteArray(0).toRequestBody(null)
            else -> null
        }
        return Network.call(builder.method(method, body).build()).use { Pair(it.code, it.body?.bytes() ?: ByteArray(0)) }
    }

    private fun prefs(c: Context) = c.getSharedPreferences("rust", Context.MODE_PRIVATE)
}
