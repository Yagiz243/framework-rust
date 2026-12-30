package prust

import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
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
    @JvmStatic external fun link(url: ByteArray)
    @JvmStatic external fun place(): ByteArray
    @JvmStatic external fun restore(place: ByteArray)
    @JvmStatic external fun picked(file: ByteArray)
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
    val app: Context? get() = context

    /** `place` : où était la personne quand Android a fermé l'application, s'il l'a fait. */
    fun start(app: Context, place: String?) {
        if (context != null) return
        context = app
        prefs(app).getString("saved", null)?.let {
            last = it
            Native.load(it.toByteArray())
        }
        background {
            Network.trim(app)
            // Restes d'une mise à jour ou d'une prise de vue.
            java.io.File(app.cacheDir, "update.apk").delete()
        }
        Native.start()
        if (!place.isNullOrEmpty()) Native.restore(place.toByteArray())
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

    /** Un lien de l'application, ouvert depuis une autre. */
    fun link(url: String) {
        Native.link(url.toByteArray())
        refresh()
    }

    fun place(): String = String(Native.place())

    /** Un fichier demandé avant qu'Android ferme l'application. */
    fun picked(file: ByteArray) {
        Native.picked(file)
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
            if (kind in Call.KINDS) {
                Call.handle(id, request)
                continue
            }
            if (kind != "http") {
                device?.handle(id, request) ?: reply(id, 503)
                continue
            }
            network.execute {
                val (status, body) = try {
                    fetch(request)
                } catch (e: OutOfMemoryError) {
                    Pair(0, "fichier trop lourd".toByteArray())
                } catch (e: Exception) {
                    // La raison, pour aider à comprendre.
                    Pair(0, Network.describe(e).toByteArray())
                }
                main.post { reply(id, status, body) }
            }
        }
    }

    private fun fetch(request: JSONObject): Pair<Int, ByteArray> {
        val list = request.getJSONArray("headers")
        var headers = List(list.length()) { list.getJSONArray(it).run { getString(0) to getString(1) } }
        val method = request.getString("method")
        val url = request.getString("url")
        if (request.isNull("photo")) {
            val body = if (request.isNull("body")) null else request.getString("body").toByteArray()
            return Network.call(Demand(method, url, headers, body)).let { Pair(it.status, it.body) }
        }
        val file = photoFile(context!!, request.getString("photo"))
        if (request.isNull("form")) {
            val part = request.optJSONArray("part")
            val demand = Demand(method, url, headers, file = file, start = part?.getLong(0) ?: 0, size = part?.getLong(1) ?: -1)
            return Network.call(demand).let { Pair(it.status, it.body) }
        }
        // Le fichier part dans un formulaire, comme depuis une page web.
        val type = headers.firstOrNull { it.first.equals("Content-Type", true) }?.second ?: "image/jpeg"
        val end = when {
            type.startsWith("image/") -> "jpg"
            type.startsWith("audio/") -> "m4a"
            type.contains("quicktime") -> "mov"
            type.contains("webm") -> "webm"
            type.startsWith("video/") -> "mp4"
            else -> "bin"
        }
        val name = request.optString("file_name").replace(Regex("[\\r\\n\"\\\\]"), " ").ifEmpty { "fichier.$end" }
        val line = "PRust" + java.util.UUID.randomUUID().toString().replace("-", "")
        headers = headers.filterNot { it.first.equals("Content-Type", true) } + ("Content-Type" to "multipart/form-data; boundary=$line")
        val before = "--$line\r\nContent-Disposition: form-data; name=\"${request.getString("form")}\"; filename=\"$name\"\r\n" +
            "Content-Type: $type\r\n\r\n"
        val answer = Network.call(Demand(method, url, headers, null, file, before.toByteArray(), "\r\n--$line--\r\n".toByteArray()))
        return Pair(answer.status, answer.body)
    }

    private fun prefs(c: Context) = c.getSharedPreferences("rust", Context.MODE_PRIVATE)
}
