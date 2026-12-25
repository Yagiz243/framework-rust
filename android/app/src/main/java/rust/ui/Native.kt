package rust.ui

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject

/** Les fonctions de ui/src/jni.rs. À appeler seulement depuis le fil principal. */
object Native {
    init { System.loadLibrary("app") }

    @JvmStatic external fun state(): ByteArray
    @JvmStatic external fun saved(): ByteArray
    @JvmStatic external fun click(id: Int)
    @JvmStatic external fun input(id: Int, text: ByteArray)
    @JvmStatic external fun load(text: ByteArray)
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
    }

    private fun prefs(c: Context) = c.getSharedPreferences("rust", Context.MODE_PRIVATE)
}
