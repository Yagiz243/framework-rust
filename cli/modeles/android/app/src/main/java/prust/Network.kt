package prust

import android.content.Context
import android.net.Uri
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.security.MessageDigest
import java.util.concurrent.TimeUnit
import okhttp3.Call
import okhttp3.EventListener
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.MediaType
import okhttp3.MediaType.Companion.toMediaTypeOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.dnsoverhttps.DnsOverHttps
import okio.BufferedSink
import okio.buffer
import okio.source

/** Une demande, écrite de la même façon pour tous les chemins. */
class Demand(
    val method: String, val url: String, val headers: List<Pair<String, String>> = emptyList(), private val content: ByteArray? = null,
    /** Un fichier à envoyer, avec ce qu'un formulaire écrit avant et après lui. Il est lu au fur et à mesure. */
    val file: File? = null, val before: ByteArray = ByteArray(0), val after: ByteArray = ByteArray(0),
    /** Un morceau du fichier : où il commence, et sa taille. Négative : jusqu'au bout. */
    val start: Long = 0, val size: Long = -1,
) {
    val body: ByteArray? get() = file?.let { before + part(it) + after } ?: content

    private val length: Long get() = if (size >= 0) size else file!!.length() - start

    private fun part(file: File): ByteArray = if (start == 0L && size < 0) file.readBytes() else RandomAccessFile(file, "r").use {
        it.seek(start)
        ByteArray(length.toInt()).apply { it.readFully(this) }
    }

    fun stream(type: MediaType?): RequestBody? = if (file == null) content?.toRequestBody(type) else object : RequestBody() {
        override fun contentType() = type
        override fun contentLength() = before.size + length + after.size
        override fun writeTo(sink: BufferedSink) {
            sink.write(before)
            file.inputStream().use {
                it.channel.position(start)
                sink.write(it.source().buffer(), length)
            }
            sink.write(after)
        }
    }
}

class Answer(val status: Int, val body: ByteArray)

/**
 * Trois chemins vers un site, car certains réseaux en coupent :
 * 0, la connexion habituelle ; 1, la même avec l'adresse demandée à un annuaire public (1.1.1.1) ;
 * 2, le moteur du navigateur d'Android. Celui qui marche est retenu pour chaque site.
 */
object Network {
    private const val FIRST = 0
    const val BROWSER = 2

    /** Note si la demande a commencé à partir. */
    private class Sent : EventListener() {
        @Volatile var yes = false
        override fun requestHeadersStart(call: Call) { yes = true }
    }

    private val usual = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS).readTimeout(30, TimeUnit.SECONDS).writeTimeout(60, TimeUnit.SECONDS)
        .build()
    private val directory by lazy {
        usual.newBuilder().dns(DnsOverHttps.Builder().client(usual).url("https://1.1.1.1/dns-query".toHttpUrl()).build()).build()
    }

    private val prefs by lazy { Bridge.app!!.getSharedPreferences("reseau", Context.MODE_PRIVATE) }

    private fun host(url: String) = Uri.parse(url).host.orEmpty()

    /** Les autres chemins servent seulement aux sites sécurisés, pas au serveur de développement. */
    private fun choice(url: String) = url.startsWith("https:") || url.startsWith("wss:")

    fun path(url: String): Int = if (choice(url)) prefs.getInt(host(url), FIRST) else FIRST

    fun keep(url: String, path: Int) {
        if (choice(url) && path != path(url)) prefs.edit().putInt(host(url), path).apply()
    }

    /** Après un échec, la prochaine connexion prendra le chemin suivant. */
    fun next(url: String, failed: Int) = keep(url, (failed + 1) % 3)

    fun client(path: Int): OkHttpClient = if (path == 1) directory else usual

    /** À appeler hors du fil principal. */
    fun call(demand: Demand): Answer {
        val first = path(demand.url)
        val paths = if (choice(demand.url)) List(3) { (first + it) % 3 } else listOf(first)
        val reasons = ArrayList<String>()
        for (path in paths) {
            val sent = Sent()
            try {
                val answer = if (path == BROWSER) Browser.call(demand) else direct(demand, client(path), sent)
                keep(demand.url, path)
                return answer
            } catch (e: IOException) {
                reasons += "${path + 1}) ${describe(e)}"
                // Lire deux fois ne change rien. Mais une autre demande déjà partie ne doit pas arriver deux fois.
                if (demand.method != "GET" && (sent.yes || path == BROWSER)) break
            }
        }
        throw IOException(reasons.joinToString(" "))
    }

    private fun direct(demand: Demand, client: OkHttpClient, sent: Sent): Answer {
        val builder = Request.Builder().url(demand.url)
        for ((name, value) in demand.headers) builder.header(name, value)
        val type = demand.headers.firstOrNull { it.first.equals("Content-Type", true) }?.second?.toMediaTypeOrNull()
        val body = demand.stream(type)
            ?: if (demand.method in listOf("POST", "PUT", "PATCH")) ByteArray(0).toRequestBody(null) else null
        val call = client.newBuilder().eventListener(sent).build().newCall(builder.method(demand.method, body).build())
        return call.execute().use { Answer(it.code, it.body?.bytes() ?: ByteArray(0)) }
    }

    /** Un gros fichier, écrit au fur et à mesure. À appeler hors du fil principal. */
    fun download(url: String, file: File) {
        val first = path(url)
        var reason: IOException? = null
        for (path in List(3) { (first + it) % 3 }) {
            try {
                if (path == BROWSER) {
                    val answer = Browser.call(Demand("GET", url))
                    if (answer.status != 200) throw IOException("HTTP ${answer.status}")
                    file.writeBytes(answer.body)
                } else {
                    client(path).newCall(Request.Builder().url(url).build()).execute().use { answer ->
                        if (answer.code != 200) throw IOException("HTTP ${answer.code}")
                        file.outputStream().use { out -> answer.body!!.byteStream().copyTo(out) }
                    }
                }
                keep(url, path)
                return
            } catch (e: IOException) {
                reason = e
            }
        }
        throw reason!!
    }

    private fun name(src: String) = MessageDigest.getInstance("SHA-256").digest(src.toByteArray()).joinToString("") { "%02x".format(it) }

    /** Ce que les photos, les sons et les vidéos déjà vus peuvent prendre, en tout. */
    private const val CACHE_LIMIT = 25_000_000L
    @Volatile private var written = 0

    /** Garde les fichiers vus le plus récemment, dans la limite. Le dernier écrit reste : il est peut-être en lecture. */
    @Synchronized
    fun trim(context: Context, keep: File? = null) {
        val old = System.currentTimeMillis() - TimeUnit.DAYS.toMillis(7)
        val files = listOf("photos", "media").flatMap { File(context.cacheDir, it).listFiles().orEmpty().toList() }
        var total = 0L
        // Les dates sont lues une fois : un fichier revu pendant le tri ne le dérange pas.
        for ((file, seen) in files.map { it to it.lastModified() }.sortedByDescending { it.second }) {
            total += file.length()
            if (file != keep && (total > CACHE_LIMIT || seen < old)) {
                total -= file.length()
                file.delete()
            }
        }
    }

    /** Une photo d'Internet, gardée sur le téléphone : la revoir ne coûte plus de connexion. */
    fun photo(context: Context, src: String): ByteArray {
        val folder = File(context.cacheDir, "photos").apply { mkdirs() }
        val file = File(folder, name(src))
        // Le fichier peut partir entre-temps, si le cache est plein.
        runCatching { file.readBytes() }.getOrNull()?.let {
            file.setLastModified(System.currentTimeMillis())
            return it
        }
        val agent = "P-Rust/0.1 (${context.packageName}; +https://github.com/Yagiz243/p-rust)"
        val answer = call(Demand("GET", src, listOf("User-Agent" to agent)))
        if (answer.status != 200) throw IOException("photo : ${answer.status}")
        val part = File(file.path + ".${System.nanoTime()}")
        part.writeBytes(answer.body)
        part.renameTo(file)
        if (++written % 10 == 0) trim(context, file)
        return answer.body
    }

    /** Un son ou une vidéo : lu directement, ou rapporté d'abord si le site demande un autre chemin. */
    fun media(context: Context, src: String): String {
        if (path(src) == 0) return src
        val file = File(File(context.cacheDir, "media").apply { mkdirs() }, name(src))
        if (!file.exists()) {
            val answer = call(Demand("GET", src))
            if (answer.status != 200) return src
            val part = File(file.path + ".part")
            part.writeBytes(answer.body)
            part.renameTo(file)
            trim(context, file)
        } else {
            file.setLastModified(System.currentTimeMillis())
        }
        return file.path
    }

    fun describe(e: Exception) = "${e.javaClass.simpleName.removeSuffix("Exception")} ${e.message.orEmpty()}".trim().take(300)
}
