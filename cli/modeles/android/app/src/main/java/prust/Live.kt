package prust

import java.util.concurrent.TimeUnit
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject

/** Les connexions en temps réel. Statuts pour Rust : 1 ouverte, 2 message, 3 fermée. */
object Live {
    private class Line(val send: (String) -> Unit, val close: () -> Unit)

    private val lines = HashMap<String, Line>()

    fun handle(id: Int, request: JSONObject) {
        val name = request.getString("name")
        when (request.getString("kind")) {
            "connect" -> {
                lines.remove(name)?.close?.invoke()
                try {
                    connect(id, name, request.getString("url"))
                } catch (e: IllegalArgumentException) {
                    Bridge.onMain { Bridge.reply(id, 3) }
                }
            }
            "emit" -> lines[name]?.send?.invoke(request.getString("text"))
            "disconnect" -> lines.remove(name)?.close?.invoke()
        }
    }

    private fun connect(id: Int, name: String, url: String) {
        val path = Network.path(url)
        var opened = false
        lateinit var line: Line

        // Sur le fil principal. Ne transmet que les événements de la connexion actuelle.
        fun tell(status: Int, text: String) {
            if (status == 1) opened = true
            if (lines[name] !== line) return
            if (status == 3) {
                lines.remove(name)
                if (!opened) Network.next(url, path)
            }
            Bridge.reply(id, status, text.toByteArray())
        }

        if (path == Network.BROWSER) {
            val number = Browser.connect(url, ::tell)
            line = Line({ Browser.emit(url, number, it) }, { Browser.close(url, number) })
        } else {
            // Le ping détecte une connexion coupée sans prévenir, par exemple en changeant de réseau.
            val client = Network.client(path).newBuilder().pingInterval(25, TimeUnit.SECONDS).build()
            val socket = client.newWebSocket(Request.Builder().url(url).build(), object : WebSocketListener() {
                private fun say(status: Int, text: String = "") = Bridge.onMain { tell(status, text) }

                override fun onOpen(webSocket: WebSocket, response: Response) = say(1)
                override fun onMessage(webSocket: WebSocket, text: String) = say(2, text)
                override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
                    webSocket.close(1000, null)
                    say(3)
                }
                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) = say(3)
            })
            line = Line({ socket.send(it) }, { socket.close(1000, null) })
        }
        lines[name] = line
    }
}
