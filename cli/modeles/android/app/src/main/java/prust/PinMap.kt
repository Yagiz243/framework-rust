package prust

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.*
import org.json.JSONObject

/** Le côté d'une image de la carte, en dp. */
private const val TILE = 256.0

/** La place d'un point sur la carte du monde, de 0 à 1. */
private fun spot(pin: JSONObject): Pair<Double, Double> {
    val a = Math.toRadians(pin.getDouble("latitude").coerceIn(-85.0, 85.0))
    return Pair((pin.getDouble("longitude") + 180) / 360, (1 - ln(tan(a) + 1 / cos(a)) / Math.PI) / 2)
}

/** L'inverse de `spot` : « latitude,longitude ». */
private fun place(x: Double, y: Double): String {
    val latitude = Math.toDegrees(atan(sinh(Math.PI * (1 - 2 * y))))
    return "$latitude,${((x % 1 + 1) % 1) * 360 - 180}"
}

/** Où l'on regarde. Gardé à part, pour revenir au même endroit après avoir ouvert un point. */
private class Sight {
    var x by mutableDoubleStateOf(0.5427)
    var y by mutableDoubleStateOf(0.5121)
    var zoom by mutableDoubleStateOf(11.0)
    var done = false

    fun closer(by: Double, dx: Double, dy: Double) {
        val old = TILE * 2.0.pow(zoom)
        zoom = (zoom + by).coerceIn(3.0, 18.0)
        val new = TILE * 2.0.pow(zoom)
        x += dx / old - dx / new
        y += dy / old - dy / new
    }
}

private var last: Sight? = null

/** Une carte d'OpenStreetMap qu'on déplace et qu'on agrandit du doigt, avec des points à toucher. */
@Composable
fun PinMap(w: JSONObject, modifier: Modifier) {
    val pins = w.nodes("pins")
    val sight = remember { (if (Places.back) last else null) ?: Sight().also { last = it } }
    BoxWithConstraints(modifier.holds().fillMaxWidth().height(w.getInt("height").dp).clipToBounds().background(Color(0xFFDFE8E4))) {
        val width = maxWidth.value.toDouble()
        val height = maxHeight.value.toDouble()
        LaunchedEffect(pins.size) {
            // Plus aucun point : le prochain sera montré au centre.
            if (pins.isEmpty()) sight.done = false
            if (sight.done || pins.isEmpty()) return@LaunchedEffect
            sight.done = true
            val all = pins.map { spot(it) }
            val (left, right) = all.minOf { it.first } to all.maxOf { it.first }
            val (top, bottom) = all.minOf { it.second } to all.maxOf { it.second }
            sight.x = (left + right) / 2
            sight.y = (top + bottom) / 2
            val room = min((width - 90) / max(right - left, 1e-9), (height - 120) / max(bottom - top, 1e-9))
            sight.zoom = log2(room / TILE).coerceIn(3.0, 14.0)
        }
        val world = TILE * 2.0.pow(sight.zoom)
        val pick by rememberUpdatedState(w.id("pick"))
        Box(
            Modifier.fillMaxSize().pointerInput(width, height) {
                detectTapGestures { at ->
                    if (pick == null) return@detectTapGestures
                    val scale = TILE * 2.0.pow(sight.zoom)
                    // La carte reste où elle est quand le premier point arrive.
                    sight.done = true
                    Bridge.input(pick, place(sight.x + (at.x.toDp().value - width / 2) / scale, sight.y + (at.y.toDp().value - height / 2) / scale))
                }
            }.pointerInput(Unit) {
                detectTransformGestures { centroid: Offset, pan: Offset, zoom: Float, _ ->
                    val scale = TILE * 2.0.pow(sight.zoom)
                    sight.x -= pan.x.toDp().value / scale
                    sight.y -= pan.y.toDp().value / scale
                    if (zoom != 1f) sight.closer(ln(zoom.toDouble()) / ln(2.0), centroid.x.toDp().value - width / 2, centroid.y.toDp().value - height / 2)
                }
            },
        ) {
            val level = sight.zoom.roundToInt()
            val count = 1 shl level
            val side = world / count
            for (i in floor((sight.x * world - width / 2) / side).toInt()..floor((sight.x * world + width / 2) / side).toInt()) {
                for (j in floor((sight.y * world - height / 2) / side).toInt()..floor((sight.y * world + height / 2) / side).toInt()) {
                    if (j < 0 || j >= count) continue
                    val column = Math.floorMod(i, count)
                    key(level, column, j) {
                        Photo(
                            "https://tile.openstreetmap.org/$level/$column/$j.png", true,
                            Modifier.offset((width / 2 + i * side - sight.x * world).dp, (height / 2 + j * side - sight.y * world).dp)
                                .wrapContentSize(Alignment.TopStart, unbounded = true).size((side + 0.5).dp),
                        )
                    }
                }
            }
        }
        pins.forEachIndexed { i, pin ->
            key(i) {
                val (x, y) = spot(pin)
                val on = pin.getBoolean("selected")
                Column(
                    // Le bas du repère touche l'endroit exact.
                    Modifier.layout { measurable, limits ->
                        val it = measurable.measure(limits.copy(minWidth = 0, minHeight = 0))
                        layout(it.width, it.height) {
                            it.place(
                                (width / 2 + (x - sight.x) * world).dp.roundToPx() - it.width / 2,
                                (height / 2 + (y - sight.y) * world).dp.roundToPx() - it.height,
                            )
                        }
                    }.clickable { Bridge.click(pin.id("click")) }.semantics { contentDescription = pin.getString("label") },
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        pin.getString("label"),
                        Modifier.widthIn(max = 130.dp).shadow(2.dp, CircleShape)
                            .background(if (on) Color(0xFF1C1C1C) else Color.White, CircleShape).padding(horizontal = 9.dp, vertical = 3.dp),
                        color = if (on) Color.White else Color(0xFF1C1C1C), fontSize = 11.sp, lineHeight = 14.sp, fontWeight = FontWeight.Bold,
                        maxLines = 1, overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.height(3.dp))
                    Box(
                        Modifier.size(if (on) 32.dp else 26.dp).shadow(3.dp, CircleShape)
                            .background(MaterialTheme.colorScheme.primary, CircleShape).border(4.dp, Color.White, CircleShape),
                    )
                }
            }
        }
        Column(Modifier.align(Alignment.TopEnd).padding(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("+" to 1.0, "−" to -1.0).forEach { (sign, by) ->
                Box(
                    Modifier.size(44.dp).shadow(3.dp, CircleShape).clip(CircleShape).background(Color.White)
                        .clickable { sight.closer(by, 0.0, 0.0) }
                        .semantics { contentDescription = if (by > 0) say("Zoom in", "Agrandir") else say("Zoom out", "Réduire") },
                    contentAlignment = Alignment.Center,
                ) { Text(sign, color = Color(0xFF1C1C1C), fontSize = 22.sp) }
            }
        }
        Text(
            "© OpenStreetMap", fontSize = 10.sp, lineHeight = 12.sp, color = Color(0xFF333333),
            modifier = Modifier.align(Alignment.BottomEnd).background(Color(0xCCFFFFFF)).padding(horizontal = 4.dp, vertical = 1.dp),
        )
    }
}
