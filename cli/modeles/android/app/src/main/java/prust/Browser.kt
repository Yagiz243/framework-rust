package prust

import android.annotation.SuppressLint
import android.net.Uri
import android.util.Base64
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.webkit.WebViewClient
import java.io.IOException
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import java.util.concurrent.atomic.AtomicInteger
import org.json.JSONArray
import org.json.JSONObject

/**
 * Parle au serveur avec le moteur du navigateur d'Android, sans rien afficher. Une page vide, écrite ici,
 * reçoit l'adresse du site : le navigateur la laisse donc lui parler. Elle ne charge aucun code du site.
 */
object Browser {
    private class Page(val view: WebView) {
        var ready = false
        val waiting = ArrayList<String>()
    }

    private val pages = HashMap<String, Page>()
    private val demands = ConcurrentHashMap<Int, Demand>()
    private val answers = ConcurrentHashMap<Int, CompletableFuture<Answer>>()
    private val sockets = ConcurrentHashMap<Int, (Int, String) -> Unit>()
    private val numbers = AtomicInteger()

    private const val HTML = """<!doctype html><script>
const S={};
const text=e=>btoa(unescape(encodeURIComponent(String(e))));
async function go(id){
  try{
    const q=JSON.parse(P.demand(id)),b=P.body(id);
    const r=await fetch(q.url,{method:q.method,headers:q.headers,credentials:'omit',signal:AbortSignal.timeout?AbortSignal.timeout(60000):undefined,
      body:b===null||b===undefined?undefined:Uint8Array.from(atob(b),c=>c.charCodeAt(0))});
    const a=new Uint8Array(await r.arrayBuffer());let s='';
    for(let i=0;i<a.length;i+=32768)s+=String.fromCharCode.apply(null,a.subarray(i,i+32768));
    P.done(id,r.status,btoa(s));
  }catch(e){P.done(id,0,text(e))}}
function connect(id,url){
  const s=S[id]=new WebSocket(url);
  s.onopen=()=>P.live(id,1,'');s.onmessage=e=>P.live(id,2,String(e.data));s.onclose=()=>{delete S[id];P.live(id,3,'')}}
</script>"""

    /** Ce que la page peut appeler. */
    private object Door {
        @JavascriptInterface fun demand(id: Int): String {
            val demand = demands[id] ?: return "{}"
            return JSONObject().put("url", demand.url).put("method", demand.method)
                .put("headers", JSONArray(demand.headers.map { JSONArray(listOf(it.first, it.second)) })).toString()
        }

        @JavascriptInterface fun body(id: Int): String? = demands[id]?.body?.let { Base64.encodeToString(it, Base64.NO_WRAP) }

        @JavascriptInterface fun done(id: Int, status: Int, body: String) {
            answers[id]?.complete(Answer(status, Base64.decode(body, Base64.DEFAULT)))
        }

        @JavascriptInterface fun live(id: Int, status: Int, text: String) {
            Bridge.onMain {
                val tell = if (status == 3) sockets.remove(id) else sockets[id]
                tell?.invoke(status, text)
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun page(url: String): Page {
        val address = Uri.parse(url)
        val scheme = if (address.scheme == "wss" || address.scheme == "https") "https" else "http"
        val origin = "$scheme://${address.encodedAuthority}/"
        return pages.getOrPut(origin) {
            val view = WebView(Bridge.app!!)
            Page(view).also { page ->
                view.settings.javaScriptEnabled = true
                view.addJavascriptInterface(Door, "P")
                view.webViewClient = object : WebViewClient() {
                    override fun onPageFinished(web: WebView, finished: String?) {
                        page.ready = true
                        page.waiting.forEach { view.evaluateJavascript(it, null) }
                        page.waiting.clear()
                    }
                }
                view.loadDataWithBaseURL(origin, HTML, "text/html", "utf-8", null)
            }
        }
    }

    /** Sur le fil principal. */
    private fun run(url: String, script: String) {
        val page = page(url)
        if (page.ready) page.view.evaluateJavascript(script, null) else page.waiting += script
    }

    /** Hors du fil principal : attend la réponse. */
    fun call(demand: Demand): Answer {
        val id = numbers.incrementAndGet()
        val future = CompletableFuture<Answer>()
        demands[id] = demand
        answers[id] = future
        try {
            Bridge.onMain {
                try {
                    run(demand.url, "go($id)")
                } catch (e: Exception) {
                    // Pas de navigateur sur ce téléphone.
                    future.completeExceptionally(e)
                }
            }
            val answer = future.get(70, TimeUnit.SECONDS)
            if (answer.status == 0) throw IOException(String(answer.body))
            return answer
        } catch (e: TimeoutException) {
            throw IOException("navigateur sans réponse")
        } catch (e: java.util.concurrent.ExecutionException) {
            throw IOException("navigateur : ${e.cause?.message}")
        } finally {
            demands.remove(id)
            answers.remove(id)
        }
    }

    /** Ouvre une connexion en temps réel, depuis le fil principal. `tell` reçoit les statuts de `Live`. */
    fun connect(url: String, tell: (Int, String) -> Unit): Int {
        val id = numbers.incrementAndGet()
        sockets[id] = tell
        try {
            run(url, "connect($id,${JSONObject.quote(url)})")
        } catch (e: Exception) {
            Bridge.onMain { sockets.remove(id)?.invoke(3, "") }
        }
        return id
    }

    fun emit(url: String, id: Int, text: String) = run(url, "S[$id]?.send(${JSONObject.quote(text)})")

    fun close(url: String, id: Int) {
        sockets.remove(id)
        run(url, "S[$id]?.close()")
    }
}
