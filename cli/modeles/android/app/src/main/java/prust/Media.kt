package prust

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaPlayer
import android.util.LruCache
import android.view.Gravity
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.MediaController
import android.widget.VideoView
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import java.net.URL
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.json.JSONObject

private fun remote(src: String) = "://" in src

private val images = object : LruCache<String, Bitmap>(24 * 1024 * 1024) {
    override fun sizeOf(key: String, value: Bitmap) = value.byteCount
}

/** Une photo gardée par l'application, ou prise sur Internet. */
@Composable
fun Photo(src: String, whole: Boolean, modifier: Modifier) {
    val context = LocalContext.current
    val image by produceState(images.get(src), src) {
        value = images.get(src) ?: withContext(Dispatchers.IO) {
            try {
                if (remote(src)) {
                    val connection = URL(src).openConnection()
                    connection.connectTimeout = 15_000
                    connection.readTimeout = 30_000
                    connection.getInputStream().use { BitmapFactory.decodeStream(it) }
                } else {
                    BitmapFactory.decodeFile(photoFile(context, src).path)
                }
            } catch (e: Exception) {
                null
            }
        }?.also { images.put(src, it) }
    }
    Box(modifier) {
        image?.let {
            Image(
                it.asImageBitmap(), "Photo", Modifier.fillMaxSize(),
                contentScale = if (whole) ContentScale.Fit else ContentScale.Crop,
            )
        }
    }
}

/** Un seul son à la fois, comme dans toutes les messageries. */
private object Sound {
    var src by mutableStateOf("")
    var playing by mutableStateOf(false)
    var position by mutableIntStateOf(0)
    var length by mutableIntStateOf(0)
    private var player: MediaPlayer? = null

    fun toggle(target: String, path: String) {
        val current = player
        if (src == target && current != null) {
            if (playing) current.pause() else current.start()
            playing = !playing
            return
        }
        stop()
        val fresh = MediaPlayer()
        fresh.setOnPreparedListener {
            length = it.duration
            it.start()
            playing = true
        }
        fresh.setOnCompletionListener {
            playing = false
            position = 0
        }
        fresh.setOnErrorListener { _, _, _ ->
            stop()
            true
        }
        try {
            fresh.setDataSource(path)
            fresh.prepareAsync()
            player = fresh
            src = target
        } catch (e: Exception) {
            fresh.release()
        }
    }

    private fun stop() {
        player?.release()
        player = null
        src = ""
        playing = false
        position = 0
        length = 0
    }

    fun seek(part: Float) {
        position = (part * length).toInt()
        player?.seekTo(position)
    }

    fun tick() {
        if (playing) position = player?.currentPosition ?: 0
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AudioView(w: JSONObject, modifier: Modifier) {
    val context = LocalContext.current
    val src = w.getString("src")
    val mine = Sound.src == src
    val playing = mine && Sound.playing
    LaunchedEffect(playing) {
        while (playing) {
            Sound.tick()
            delay(100)
        }
    }
    val total = if (mine && Sound.length > 0) Sound.length else w.getInt("seconds") * 1000
    val shown = (if (mine && Sound.position > 0) Sound.position else total) / 1000
    val ink = LocalContentColor.current
    Row(modifier.fillMaxWidth().padding(4.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(
            Modifier.size(42.dp).background(ink.copy(alpha = 0.16f), CircleShape)
                .clickable { Sound.toggle(src, if (remote(src)) src else photoFile(context, src).path) }
                .semantics { contentDescription = if (playing) "Pause" else "Écouter" },
            contentAlignment = Alignment.Center,
        ) { Icon(icon(if (playing) "M6 19h4V5H6v14zm8-14v14h4V5h-4z" else "M8 5v14l11-7z"), null) }
        Slider(
            value = if (mine && total > 0) (Sound.position.toFloat() / total).coerceIn(0f, 1f) else 0f,
            onValueChange = { if (mine) Sound.seek(it) },
            modifier = Modifier.weight(1f).padding(horizontal = 8.dp).height(32.dp),
            thumb = { Box(Modifier.size(14.dp).background(ink, CircleShape)) },
            colors = SliderDefaults.colors(activeTrackColor = ink, inactiveTrackColor = ink.copy(alpha = 0.25f)),
        )
        Text("%d:%02d".format(shown / 60, shown % 60), fontSize = 13.sp)
    }
}

@Composable
fun VideoBox(w: JSONObject, modifier: Modifier) {
    val src = w.getString("src")
    key(src) {
        AndroidView(
            factory = { context ->
                // La vidéo garde ses proportions au milieu d'un cadre noir.
                val frame = FrameLayout(context)
                val video = VideoView(context)
                frame.setBackgroundColor(android.graphics.Color.BLACK)
                frame.addView(
                    video,
                    FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.CENTER),
                )
                val controls = MediaController(context)
                controls.setAnchorView(video)
                video.setMediaController(controls)
                video.setOnPreparedListener { video.seekTo(1) }
                video.setOnErrorListener { _, _, _ -> true }
                video.setVideoPath(if (remote(src)) src else photoFile(context, src).path)
                frame
            },
            modifier = modifier.fillMaxWidth().height(w.getInt("height").dp).semantics { contentDescription = "Vidéo" },
        )
    }
}

/** Une carte d'OpenStreetMap. Un appui ouvre l'application de cartes. */
@SuppressLint("SetJavaScriptEnabled")
@Composable
fun MapBox(w: JSONObject, modifier: Modifier) {
    val a = w.getDouble("latitude")
    val o = w.getDouble("longitude")
    val url = "https://www.openstreetmap.org/export/embed.html?bbox=${o - 0.006}%2C${a - 0.004}%2C${o + 0.006}%2C${a + 0.004}" +
        "&layer=mapnik&marker=$a%2C$o"
    Box(modifier.fillMaxWidth().height(w.getInt("height").dp).background(Color(0xFFDFE8E4))) {
        key(url) {
            AndroidView(
                factory = { context ->
                    val web = WebView(context)
                    web.settings.javaScriptEnabled = true
                    web.webViewClient = WebViewClient()
                    web.loadUrl(url)
                    web
                },
                modifier = Modifier.fillMaxSize(),
            )
        }
        if (!w.isNull("click")) {
            Box(
                Modifier.fillMaxSize().clickable { Bridge.click(w.getInt("click")) }
                    .semantics { contentDescription = "Ouvrir la carte" },
            )
        }
    }
}
