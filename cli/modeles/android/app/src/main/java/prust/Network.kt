package prust

import java.io.IOException
import java.net.ConnectException
import java.net.UnknownHostException
import java.util.concurrent.TimeUnit
import javax.net.ssl.SSLException
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.dnsoverhttps.DnsOverHttps

/**
 * Deux chemins vers Internet. Certains réseaux donnent une mauvaise adresse pour un site : on la demande
 * alors à un annuaire public (1.1.1.1), comme le font les navigateurs.
 */
object Network {
    private val usual = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS).readTimeout(30, TimeUnit.SECONDS).writeTimeout(60, TimeUnit.SECONDS)
        .build()
    private val backup by lazy {
        val directory = DnsOverHttps.Builder().client(usual).url("https://1.1.1.1/dns-query".toHttpUrl()).build()
        usual.newBuilder().dns(directory).build()
    }

    @Volatile private var useBackup = false

    val client: OkHttpClient get() = if (useBackup) backup else usual

    /** Change de chemin après un échec, pour la prochaine tentative. */
    fun swap(from: OkHttpClient) {
        useBackup = from === usual
    }

    fun call(request: Request): Response {
        val first = client
        try {
            return first.newCall(request).execute()
        } catch (e: IOException) {
            // Lire deux fois ne change rien. Le reste, seulement si rien n'est parti : une demande ne doit pas arriver deux fois.
            val unsent = request.method == "GET" || e is SSLException || e is ConnectException || e is UnknownHostException ||
                e.message.orEmpty().startsWith("failed to connect")
            if (!unsent || !request.isHttps) throw e
            swap(first)
            try {
                return client.newCall(request).execute()
            } catch (second: IOException) {
                swap(client)
                throw IOException("${describe(e)} ; secours : ${describe(second)}")
            }
        }
    }

    fun describe(e: Exception) = "${e.javaClass.simpleName} ${e.message.orEmpty()}".trim().take(160)
}
