package prust

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ImageDecoder
import android.media.MediaPlayer
import android.os.Build
import android.util.Base64
import android.util.LruCache
import android.view.Gravity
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
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import java.nio.ByteBuffer
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.ln
import kotlin.math.tan
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

private fun remote(src: String) = "://" in src

/** Le plus grand côté utile à l'écran : une photo de douze millions de points n'y gagne rien. */
private const val SIDE = 1440

private val images = object : LruCache<String, Bitmap>((Runtime.getRuntime().maxMemory() / 5).toInt()) {
    override fun sizeOf(key: String, value: Bitmap) = value.byteCount
}

private fun decode(bytes: ByteArray): Bitmap? {
    if (Build.VERSION.SDK_INT >= 28) {
        // Tient compte du sens dans lequel la photo a été prise.
        return ImageDecoder.decodeBitmap(ImageDecoder.createSource(ByteBuffer.wrap(bytes))) { decoder, info, _ ->
            val large = maxOf(info.size.width, info.size.height)
            decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
            if (large > SIDE) {
                val k = SIDE.toFloat() / large
                decoder.setTargetSize((info.size.width * k).toInt().coerceAtLeast(1), (info.size.height * k).toInt().coerceAtLeast(1))
            }
        }
    }
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)
    options.inJustDecodeBounds = false
    options.inSampleSize = 1
    while (maxOf(options.outWidth, options.outHeight) / options.inSampleSize > SIDE * 1.4) options.inSampleSize *= 2
    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)
}

/** Une photo gardée par l'application, ou prise sur Internet. */
@Composable
fun Photo(src: String, whole: Boolean, modifier: Modifier) {
    val context = LocalContext.current
    val image by produceState(images.get(src), src) {
        value = images.get(src) ?: withContext(Dispatchers.IO) {
            try {
                val bytes = when {
                    src.startsWith("data:") -> Base64.decode(src.substringAfter(','), Base64.DEFAULT)
                    remote(src) -> Network.photo(context, src)
                    else -> photoFile(context, src).readBytes()
                }
                decode(bytes)
            } catch (e: OutOfMemoryError) {
                images.evictAll()
                null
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

suspend fun playable(context: Context, src: String): String =
    if (!remote(src)) {
        photoFile(context, src).path
    } else {
        withContext(Dispatchers.IO) { runCatching { Network.media(context, src) }.getOrDefault(src) }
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
    val scope = rememberCoroutineScope()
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
                .clickable { scope.launch { Sound.toggle(src, playable(context, src)) } }
                .semantics { contentDescription = if (playing) "Pause" else say("Play", "Écouter") },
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
        val scope = rememberCoroutineScope()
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
                // Les commandes n'arrivent qu'à la première touche : posées d'avance, Android les affiche par-dessus la page.
                var ready = false
                frame.setOnClickListener {
                    if (!ready) {
                        ready = true
                        val controls = MediaController(context)
                        controls.setAnchorView(video)
                        video.setMediaController(controls)
                        video.start()
                        frame.isClickable = false
                    }
                }
                video.setOnPreparedListener { video.seekTo(1) }
                video.setOnErrorListener { _, _, _ -> true }
                scope.launch { video.setVideoPath(playable(context, src)) }
                frame
            },
            modifier = modifier.fillMaxWidth().height(w.getInt("height").dp).semantics { contentDescription = say("Video", "Vidéo") },
        )
    }
}

/** Une carte d'OpenStreetMap. Un appui ouvre l'application de cartes. */
@Composable
fun MapBox(w: JSONObject, modifier: Modifier) {
    // Les images d'OpenStreetMap, posées autour du point.
    val zoom = 16
    val n = (1 shl zoom).toDouble()
    val latitude = Math.toRadians(w.getDouble("latitude").coerceIn(-85.0, 85.0))
    val x = (w.getDouble("longitude") + 180.0) / 360.0 * n
    val y = (1 - ln(tan(latitude) + 1 / cos(latitude)) / Math.PI) / 2 * n
    val side = 180f
    BoxWithConstraints(
        modifier.fillMaxWidth().height(w.getInt("height").dp).clipToBounds().background(Color(0xFFDFE8E4)),
    ) {
        val halfW = maxWidth.value / 2
        val halfH = maxHeight.value / 2
        for (tx in floor(x - halfW / side).toInt()..floor(x + halfW / side).toInt()) {
            for (ty in floor(y - halfH / side).toInt()..floor(y + halfH / side).toInt()) {
                if (ty < 0 || ty >= n.toInt()) continue
                val column = Math.floorMod(tx, n.toInt())
                key(column, ty) {
                    Photo(
                        "https://tile.openstreetmap.org/$zoom/$column/$ty.png", true,
                        Modifier.offset((halfW + (tx - x) * side).dp, (halfH + (ty - y) * side).dp)
                            .wrapContentSize(Alignment.TopStart, unbounded = true).size(side.dp),
                    )
                }
            }
        }
        Box(
            Modifier.align(Alignment.Center).size(24.dp)
                .background(Color.White, CircleShape).padding(4.dp)
                .background(MaterialTheme.colorScheme.primary, CircleShape),
        )
        Text(
            "© OpenStreetMap", fontSize = 10.sp, lineHeight = 12.sp, color = Color(0xFF333333),
            modifier = Modifier.align(Alignment.BottomEnd).background(Color(0xCCFFFFFF)).padding(horizontal = 4.dp, vertical = 1.dp),
        )
        if (!w.isNull("click")) {
            Box(
                Modifier.fillMaxSize().clickable { Bridge.click(w.getInt("click")) }
                    .semantics { contentDescription = say("Open the map", "Ouvrir la carte") },
            )
        }
    }
}
