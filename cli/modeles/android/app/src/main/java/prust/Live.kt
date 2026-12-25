package prust

import java.util.concurrent.TimeUnit
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject

/** Les connexions en temps réel. Statuts pour Rust : 1 ouverte, 2 message, 3 fermée. */
object Live {
    // Le ping détecte une connexion coupée sans prévenir, par exemple en changeant de réseau.
    private fun client(base: OkHttpClient) = base.newBuilder().pingInterval(25, TimeUnit.SECONDS).build()
    private val sockets = HashMap<String, WebSocket>()

    fun handle(id: Int, request: JSONObject) {
        val name = request.getString("name")
        when (request.getString("kind")) {
            "connect" -> {
                sockets.remove(name)?.cancel()
                val target = try {
                    Request.Builder().url(request.getString("url")).build()
                } catch (e: IllegalArgumentException) {
                    Bridge.onMain { Bridge.reply(id, 3) }
                    return
                }
                val base = Network.client
                sockets[name] = client(base).newWebSocket(target, Listener(name, id, base))
            }
            "emit" -> sockets[name]?.send(request.getString("text"))
            "disconnect" -> sockets.remove(name)?.close(1000, null)
        }
    }

    private class Listener(private val name: String, private val id: Int, private val base: OkHttpClient) : WebSocketListener() {
        private var opened = false

        /** Ne transmet que les événements de la connexion actuelle. */
        private fun tell(socket: WebSocket, status: Int, text: String = "") = Bridge.onMain {
            if (sockets[name] === socket) {
                if (status == 3) sockets.remove(name)
                Bridge.reply(id, status, text.toByteArray())
            }
        }

        override fun onOpen(webSocket: WebSocket, response: Response) {
            opened = true
            tell(webSocket, 1)
        }
        override fun onMessage(webSocket: WebSocket, text: String) = tell(webSocket, 2, text)
        override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
            webSocket.close(1000, null)
            tell(webSocket, 3)
        }
        override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
            if (!opened && response == null) Network.swap(base)
            tell(webSocket, 3)
        }
    }
}
