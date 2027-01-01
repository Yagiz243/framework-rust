package prust

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Matrix
import android.net.Uri
import android.view.TextureView
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.VerticalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.VideoSize
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import java.io.File
import kotlin.math.abs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import org.json.JSONObject

/** Les allures choisies par l'application, avec `look`. */
class Look(theme: JSONObject) {
    val pill = theme.optBoolean("pill")
    val glass = theme.optBoolean("glass")
    val outline = theme.optBoolean("outline")
    val compact = theme.optBoolean("compact")
    val system = theme.optBoolean("system_font")
    val fill = if (theme.has("fill")) hex(theme.getString("fill")) else null
    val onFill = if (theme.has("on_fill")) hex(theme.getString("on_fill")) else null
}

val LocalLook = staticCompositionLocalOf { Look(JSONObject()) }

/** Le fond des boutons principaux, et ce qu'on écrit dessus. */
@Composable
fun fill(): Color = LocalLook.current.fill ?: MaterialTheme.colorScheme.primary

@Composable
fun onFill(): Color = LocalLook.current.onFill ?: MaterialTheme.colorScheme.onPrimary

/** Vrai dans une grille serrée, où les images n'ont pas de coins arrondis. */
val LocalTight = compositionLocalOf { false }

/** Vrai dans le panneau qui monte du bas : les lignes n'y ont pas de cadre. */
val LocalInSheet = compositionLocalOf { false }

/** La taille des titres dépend de l'endroit : grands sur la page, petits dans une carte ou un commentaire. */
val LocalHeading = compositionLocalOf { 0 }

/** La marge de la page, que les rangées qui défilent traversent. */
val LocalSide = compositionLocalOf { 0.dp }

const val HEART =
    "~M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"
private const val FIND = "~M21 21l-4.34-4.34M11 3a8 8 0 1 0 0 16a8 8 0 0 0 0-16"
private const val MUTE =
    "~M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM22 9l-6 6M16 9l6 6"
private const val LOUD =
    "~M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM16 9a5 5 0 0 1 0 6M19.364 18.364a9 9 0 0 0 0-12.728"
/** Le même badge, au trait : plusieurs côte à côte restent lisibles. */
const val BADGE_LINE =
    "~M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76M9 12l2 2 4-4"

const val BADGE =
    "M23 12l-2.44-2.79.34-3.69-3.61-.82-1.89-3.2L12 2.96 8.6 1.5 6.71 4.69 3.1 5.5l.34 3.7L1 12l2.44 2.79-.34 3.7 3.61.82L8.6 22.5l3.4-1.47 3.4 1.46 1.89-3.19 3.61-.82-.34-3.69L23 12zm-12.91 4.72l-3.8-3.81 1.48-1.48 2.32 2.33 5.85-5.87 1.48 1.48-7.33 7.35z"

fun JSONObject.on(name: String) = optBoolean(name)

/** Un petit nombre de la couleur des boutons, comme sur les messages non lus. */
@Composable
fun Dot(text: String, modifier: Modifier) {
    Box(
        modifier.heightIn(min = 18.dp).widthIn(min = 18.dp).background(fill(), CircleShape)
            .padding(horizontal = 5.dp),
        contentAlignment = Alignment.Center,
    ) { Text(text, fontSize = 11.sp, lineHeight = 14.sp, fontWeight = FontWeight.Bold, color = onFill()) }
}

// L'endroit qu'on lisait

/** En revenant en arrière, on retrouve chaque écran là où on l'avait laissé. */
object Places {
    var back = false
    val scrolls = HashMap<String, ScrollState>()
    val lists = HashMap<String, LazyListState>()
    val pages = HashMap<String, Int>()

    /** Le côté d'où arrive la page après un balayage : 1 à droite, -1 à gauche. */
    var turn = 0

    /** Vrai quand le doigt s'est posé sur quelque chose qui glisse déjà de côté. */
    var held = false

    /** Un écran se reconnaît à son titre et à l'onglet choisi en haut. */
    fun of(w: JSONObject): String {
        val first = w.nodes().firstOrNull()
        val tab = if (first?.getString("type") == "chips") first.nodes().indexOfFirst { it.getBoolean("selected") } else -1
        return "${w.getString("title")}#$tab"
    }

    fun <T : Any> state(kept: HashMap<String, T>, place: String, make: () -> T): T {
        val old = if (back) kept[place] else null
        return (old ?: make()).also { kept[place] = it }
    }
}

// Balayer la page

/** Une rangée qui défile garde son geste, même si le doigt part un peu en diagonale. */
fun Modifier.holds(on: () -> Boolean = { true }): Modifier = pointerInput(Unit) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false)
        if (on()) Places.held = true
    }
}

/** Balayer la page vers la gauche ou la droite passe à l'onglet voisin de `tabs`. */
class Swipe(private val tabs: JSONObject?, private val slide: Animatable<Float, *>, private val wide: Float, private val scope: CoroutineScope) {
    /** Le contenu suit le doigt. */
    val follow = if (tabs == null) Modifier else Modifier.graphicsLayer { translationX = slide.value }

    /** Le geste. Une rangée qui défile, une carte ou un curseur le prend avant nous. */
    @Composable
    fun gesture(): Modifier {
        if (tabs == null) return Modifier
        val now by rememberUpdatedState(tabs)
        return Modifier.pointerInput(Unit) {
            awaitEachGesture {
                val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
                Places.held = false
                val speed = VelocityTracker()
                var ours = false
                var x = 0f
                while (true) {
                    // Les composants de la page ont déjà vu ce mouvement : s'ils l'ont pris, on le laisse.
                    val touch = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                    val move = touch.position - down.position
                    if (!ours) {
                        if (Places.held || touch.isConsumed && touch.positionChanged() || !touch.pressed) {
                            return@awaitEachGesture
                        }
                        if (move.getDistance() < viewConfiguration.touchSlop) continue
                        if (abs(move.x) < abs(move.y) * 1.4f) return@awaitEachGesture
                        ours = true
                    }
                    speed.addPosition(touch.uptimeMillis, touch.position)
                    x = if (neighbour(now, if (move.x < 0) 1 else -1) == null) move.x / 4 else move.x
                    val place = x
                    scope.launch { slide.snapTo(place) }
                    touch.consume()
                    if (!touch.pressed) break
                }
                if (ours) finish(neighbour(now, if (x < 0) 1 else -1), x, speed.calculateVelocity().x)
            }
        }
    }

    private fun finish(next: JSONObject?, x: Float, speed: Float) {
        val way = if (x < 0) 1 else -1
        val far = abs(x) > wide * 0.28f || speed * way < -900f && abs(x) > 20f
        scope.launch {
            if (next != null && far) {
                slide.animateTo(-way * wide, tween(110))
                Places.turn = way
                slide.snapTo(way * wide)
                Bridge.click(next.id("click"))
            }
            slide.animateTo(0f, tween(200))
            Places.turn = 0
        }
    }

    private fun neighbour(tabs: JSONObject, way: Int): JSONObject? {
        val all = tabs.nodes()
        return all.getOrNull(all.indexOfFirst { it.getBoolean("selected") } + way)
    }
}

@Composable
fun rememberSwipe(tabs: JSONObject?): Swipe {
    val wide = with(LocalDensity.current) { LocalConfiguration.current.screenWidthDp.dp.toPx() }
    val slide = remember { Animatable(Places.turn * wide) }
    val scope = rememberCoroutineScope()
    // Un nouvel écran arrive du bon côté.
    LaunchedEffect(Unit) {
        if (Places.turn != 0) {
            Places.turn = 0
            slide.animateTo(0f, tween(200))
        }
    }
    return Swipe(tabs, slide, wide, scope)
}

// Boutons et pastilles

@Composable
fun IconButtonBox(w: JSONObject, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val look = LocalLook.current
    val click = w.id("click")
    val primary = w.getBoolean("primary")
    val plain = w.on("plain")
    val active = w.on("active")
    val small = w.on("small")
    val count = w.optString("count")
    val counted = w.has("count")
    val dot = w.optString("dot")
    val ink = when {
        w.has("tint") -> hex(w.getString("tint"))
        active || w.on("accent") -> colors.primary
        primary -> onFill()
        else -> LocalContentColor.current
    }
    val fill = when {
        plain -> Color.Transparent
        primary -> fill()
        look.pill -> colors.surface
        else -> colors.onSurface.copy(alpha = 0.07f)
    }
    // Le cœur rebondit quand on l'allume.
    val pop = remember { Animatable(1f) }
    var before by remember { mutableStateOf(active) }
    LaunchedEffect(active) {
        if (active && !before) {
            pop.snapTo(0.6f)
            pop.animateTo(1f, spring(dampingRatio = 0.4f, stiffness = 700f))
        }
        before = active
    }
    val side = if (small) 36.dp else if (look.compact) 44.dp else 48.dp
    Box(modifier) {
        Row(
            Modifier.heightIn(min = side).widthIn(min = side)
                .graphicsLayer { alpha = if (click == null && !plain) 0.5f else 1f }
                .clip(CircleShape).background(fill)
                .then(if (look.pill && !plain && !primary) Modifier.border(1.dp, colors.outline, CircleShape) else Modifier)
                .clickable(enabled = click != null) { Bridge.click(click) }
                .semantics { if (w.getString("label").isNotEmpty()) contentDescription = w.getString("label") }
                .padding(horizontal = if (counted) 6.dp else 0.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                icon(w.getString("icon"), active), null,
                Modifier.size(if (small) 17.dp else 23.dp).graphicsLayer { scaleX = pop.value; scaleY = pop.value }, tint = ink,
            )
            if (counted) Text(count, fontSize = if (small) 12.5.sp else 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
        }
        if (dot.isNotEmpty()) Dot(dot, Modifier.align(Alignment.TopEnd).offset(x = 3.dp, y = (-2).dp))
    }
}

/** Bouton court, sans fond, ou foncé. */
@Composable
fun SmallButton(w: JSONObject, modifier: Modifier, shape: Shape) {
    val colors = MaterialTheme.colorScheme
    val click = w.id("click")
    val plain = w.on("plain")
    val small = w.on("small")
    val own = if (w.has("tint")) hex(w.getString("tint")) else if (w.on("accent")) colors.primary else null
    val (fill, ink) = when {
        plain -> Color.Transparent to (own ?: LocalContentColor.current)
        w.getBoolean("primary") -> fill() to onFill()
        w.on("solid") -> (if (colors.background.red < 0.5f) Color(0xFF2A2A2A) else colors.onSurface) to Color.White
        else -> colors.surface to (own ?: colors.onSurface)
    }
    val border = !plain && !w.getBoolean("primary") && !w.on("solid")
    Box(
        // Sans fond, le texte s'aligne avec ce qui l'entoure.
        (if (small) (if (plain) modifier.offset(x = (-6).dp) else modifier) else modifier.fillMaxWidth())
            .heightIn(min = if (small) 38.dp else 48.dp).clip(shape).background(fill)
            .then(if (border) Modifier.border(1.dp, colors.outline, shape) else Modifier)
            .clickable(enabled = click != null) { Bridge.click(click) }
            .padding(horizontal = if (plain) 6.dp else 16.dp),
        contentAlignment = Alignment.Center,
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
            val mark = w.optString("icon")
            if (mark.isNotEmpty()) Icon(icon(mark), null, Modifier.size(17.dp), tint = ink)
            Text(w.getString("label"), color = ink, style = style("small"), maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
fun Chips(w: JSONObject, modifier: Modifier, night: Boolean = false) {
    val colors = MaterialTheme.colorScheme
    val look = LocalLook.current
    val lines = w.on("lines")
    val side = if (night) 16.dp else LocalSide.current
    val scroll = rememberScrollState()
    // L'onglet choisi reste visible.
    val spots = remember { mutableStateMapOf<Int, IntRange>() }
    val chosen = spots[w.nodes().indexOfFirst { it.getBoolean("selected") }]
    if (lines) {
        LaunchedEffect(chosen, scroll.viewportSize) {
            if (scroll.viewportSize == 0 || chosen == null) return@LaunchedEffect
            val (start, end) = chosen.first to chosen.last
            if (end > scroll.value + scroll.viewportSize || start < scroll.value) {
                scroll.animateScrollTo(((start + end - scroll.viewportSize) / 2).coerceAtLeast(0))
            }
        }
    }
    val rule = if (night) Color(0xFF262626) else colors.outlineVariant
    Row(
        modifier.fillMaxWidth().holds { scroll.maxValue > 0 }
            .then(if (lines) Modifier.drawBehind { drawRect(rule, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) } else Modifier)
            .horizontalScroll(scroll).padding(horizontal = side),
        horizontalArrangement = Arrangement.spacedBy(if (lines) 22.dp else 8.dp),
    ) {
        w.nodes().forEachIndexed { place, c ->
            val selected = c.getBoolean("selected")
            if (lines) {
                Column(
                    Modifier.width(IntrinsicSize.Max)
                        .onGloballyPositioned {
                            val start = it.positionInParent().x.toInt()
                            spots[place] = start..start + it.size.width
                        }
                        .clickable { Bridge.click(c.id("click")) },
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    val ink = if (night) Color.White else colors.onSurface
                    Text(
                        c.getString("label"), Modifier.padding(vertical = 12.dp), maxLines = 1, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold,
                        color = if (selected) ink else ink.copy(alpha = 0.66f),
                    )
                    Box(Modifier.fillMaxWidth().height(2.5.dp).background(if (selected) colors.primary else Color.Transparent))
                }
                return@forEachIndexed
            }
            val soft = look.outline && !night
            val fill = when {
                night && !selected -> Color(0xFF1C1C1C)
                selected && soft -> colors.primary.copy(alpha = 0.14f)
                selected -> fill()
                else -> colors.surface
            }
            Surface(
                selected = selected, onClick = { Bridge.click(c.id("click")) },
                modifier = Modifier.height(if (look.compact) 40.dp else 44.dp), shape = CircleShape, color = fill,
                contentColor = if (night && !selected) Color.White else if (selected && !soft) onFill() else colors.onSurface,
                border = when {
                    night -> BorderStroke(1.dp, if (selected) colors.primary else Color(0xFF3A3A3A))
                    selected && soft -> BorderStroke(1.dp, colors.primary)
                    selected -> null
                    else -> BorderStroke(1.dp, colors.outline)
                },
            ) {
                Row(
                    Modifier.padding(horizontal = if (look.compact) 14.dp else 18.dp),
                    horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically,
                ) {
                    val mark = c.optString("icon")
                    if (mark.isNotEmpty()) Icon(icon(mark), null, Modifier.size(16.dp), tint = LocalContentColor.current.copy(alpha = 0.7f))
                    Text(c.getString("label"), style = style("small").copy(fontSize = if (look.compact) 13.sp else 15.sp))
                }
            }
        }
    }
}

@Composable
fun SearchBar(w: JSONObject, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface(
        { Bridge.click(w.id("click")) }, modifier.fillMaxWidth().height(58.dp), shape = CircleShape, color = colors.surface,
        border = BorderStroke(1.dp, colors.outline),
    ) {
        Row(
            Modifier.padding(start = 18.dp, end = 8.dp), horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(icon(FIND), null, Modifier.size(18.dp))
            Column(Modifier.weight(1f)) {
                Text(w.getString("label"), fontSize = 14.sp, lineHeight = 18.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                val detail = w.getString("detail")
                if (detail.isNotEmpty()) Text(detail, fontSize = 12.sp, lineHeight = 16.sp, color = colors.onSurfaceVariant, maxLines = 1)
            }
            Box(Modifier.size(42.dp).background(fill(), CircleShape), contentAlignment = Alignment.Center) {
                Icon(icon(FIND), null, Modifier.size(18.dp), tint = onFill())
            }
        }
    }
}

@Composable
fun Words(w: JSONObject, place: Modifier, base: TextStyle, ink: Color) {
    val click = w.id("click")
    val modifier = if (click == null) place else place.clickable { Bridge.click(click) }
    val color = if (w.has("tint")) hex(w.getString("tint")) else if (w.on("accent")) MaterialTheme.colorScheme.primary else ink
    val type = when {
        w.on("eyebrow") -> base.copy(fontSize = 11.5.sp, lineHeight = 16.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.09.em)
        w.on("small") -> base.copy(fontSize = 12.sp, lineHeight = 16.sp)
        else -> base
    }
    val value = w.getString("value").let { if (w.on("eyebrow")) it.uppercase() else it }
    val badges = w.optString("badges")
    val mark = w.optString("icon")
    val center = w.getBoolean("center")
    val lines = if (w.on("one_line")) 1 else w.optInt("max_lines", Int.MAX_VALUE)
    val text: @Composable (Modifier) -> Unit = {
        Text(
            value, it, color = color, textAlign = if (center) TextAlign.Center else null, style = type,
            maxLines = lines, overflow = TextOverflow.Ellipsis,
        )
    }
    if (badges.isNotEmpty() || mark.isNotEmpty()) {
        Row(
            if (center) modifier.fillMaxWidth() else modifier, verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(if (badges.isEmpty()) 6.dp else 5.dp, if (center) Alignment.CenterHorizontally else Alignment.Start),
        ) {
            if (mark.isNotEmpty()) Icon(icon(mark), null, Modifier.size(if (value.isEmpty()) 19.dp else 16.dp), tint = color)
            if (value.isNotEmpty()) text(Modifier.weight(1f, fill = false))
            if (badges.isNotEmpty()) Badges(badges, (type.fontSize.value * 1.05f).coerceAtMost(18f).dp)
        }
        return
    }
    if (!w.on("verified")) return text(if (center) modifier.fillMaxWidth() else modifier)
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
        text(Modifier.weight(1f, fill = false))
        Icon(icon(BADGE), say("Verified", "Vérifié"), Modifier.size(16.dp), tint = MaterialTheme.colorScheme.primary)
    }
}

// Images

/** Deux touches : un grand cœur apparaît, puis s'en va. */
@Composable
fun Burst(count: Int, modifier: Modifier) {
    if (count == 0) return
    val time = remember(count) { Animatable(0f) }
    LaunchedEffect(count) { time.animateTo(1f, tween(750)) }
    val t = time.value
    if (t >= 1f) return
    Icon(
        icon(HEART.drop(1)), null,
        modifier.size(96.dp).graphicsLayer {
            alpha = if (t > 0.75f) (1f - t) * 4 else (t * 4).coerceAtMost(1f)
            val s = if (t < 0.25f) 0.3f + t * 3.3f else 1f + (0.45f - t).coerceAtLeast(0f) * 0.6f
            scaleX = s
            scaleY = s
        },
        tint = Color.White,
    )
}

/** Les touches sur une image ou une vidéo. */
@Composable
fun Modifier.touches(w: JSONObject, once: (() -> Unit)?, twice: (() -> Unit)?): Modifier {
    if (twice == null) return if (once == null) this else clickable { once() }
    val first by rememberUpdatedState(once)
    val second by rememberUpdatedState(twice)
    return pointerInput(w.getString("type")) { detectTapGestures(onDoubleTap = { second() }, onTap = { first?.invoke() }) }
}

@Composable
fun PhotoBox(w: JSONObject, modifier: Modifier, radius: Dp) {
    val colors = MaterialTheme.colorScheme
    val size = w.getInt("size")
    val click = w.id("click")
    val twice = w.id("double")
    val whole = w.getBoolean("whole")
    val round = w.on("round")
    val shape: Shape = if (round) CircleShape else RoundedCornerShape(radius)
    var bursts by remember { mutableIntStateOf(0) }
    var box = when {
        size > 0 -> modifier.size(size.dp)
        w.has("ratio") -> modifier.fillMaxWidth().aspectRatio(w.getDouble("ratio").toFloat())
        else -> modifier.fillMaxWidth().height(w.getInt("height").dp)
    }
    if (w.on("ring")) {
        val gold = colors.primary
        box = box.drawBehind { drawCircle(gold, this.size.minDimension / 2 + 3.8.dp.toPx(), style = Stroke(2.5.dp.toPx())) }
    }
    val empty = w.getString("photo").isEmpty()
    Box(box) {
    Box(
        Modifier.fillMaxSize().clip(shape).background(if (whole) Color.Transparent else if (empty && w.has("fallback")) tinted() else colors.onSurface.copy(alpha = 0.07f))
            .touches(w, click?.let { { Bridge.click(it) } }, twice?.let { { bursts++; Bridge.click(it) } }),
    ) {
        if (empty) Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Letter(w.optString("fallback"), if (size > 0) size.dp else 90.dp) }
        else Photo(w.getString("photo"), whole, Modifier.fillMaxSize())
        val over = w.optString("over")
        if (over.isNotEmpty()) {
            Column(
                Modifier.align(Alignment.BottomStart).fillMaxWidth()
                    .background(Brush.verticalGradient(listOf(Color.Transparent, Color.Black.copy(alpha = 0.72f))))
                    .padding(start = 12.dp, end = 12.dp, top = 34.dp, bottom = 12.dp),
            ) {
                Text(over, color = Color.White, fontSize = 14.sp, lineHeight = 18.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                val detail = w.optString("over_detail")
                if (detail.isNotEmpty()) Text(detail, color = Color.White, fontSize = 12.sp, lineHeight = 16.sp)
            }
        }
        val badge = w.optString("badge")
        if (badge.isNotEmpty()) {
            Row(
                Modifier.padding(if (LocalTight.current) 6.dp else 10.dp).background(Color.White, CircleShape).padding(horizontal = 9.dp, vertical = 3.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                if (w.has("tint")) Icon(icon(BADGE), null, Modifier.size(12.dp), tint = hex(w.getString("tint")))
                Text(badge, color = Color(0xFF1C1C1C), fontSize = 11.sp, lineHeight = 14.sp, fontWeight = FontWeight.Bold, maxLines = 1)
            }
        }
        if (w.has("heart")) {
            val loved = w.on("loved")
            Box(
                Modifier.align(Alignment.TopEnd).size(46.dp).clip(CircleShape).clickable { Bridge.click(w.id("heart")) }
                    .semantics { contentDescription = say("Favourite", "Favori") },
                contentAlignment = Alignment.Center,
            ) {
                Icon(icon(HEART, true), null, Modifier.size(23.dp), tint = Color.Black.copy(alpha = 0.28f))
                Icon(icon(HEART, loved), null, Modifier.size(22.dp), tint = if (loved) colors.primary else Color.White)
            }
        }
        Burst(bursts, Modifier.align(Alignment.Center))
    }
        if (w.on("plus")) {
            Box(
                Modifier.align(Alignment.BottomEnd).offset(x = 3.dp, y = 3.dp).size(21.dp).background(colors.background, CircleShape).padding(2.dp)
                    .background(fill(), CircleShape),
                contentAlignment = Alignment.Center,
            ) { Icon(icon("~M5 12h14M12 5v14"), null, Modifier.size(12.dp), tint = onFill()) }
        }
    }
}

@Composable
fun Strip(w: JSONObject, modifier: Modifier, item: @Composable (JSONObject, Modifier) -> Unit) {
    val children = w.nodes()
    if (w.on("paged")) {
        val pager = rememberPagerState { children.size }
        Box(modifier.fillMaxWidth().holds { pager.pageCount > 1 }) {
            HorizontalPager(pager) { i -> children.getOrNull(i)?.let { item(it, Modifier) } }
            if (children.size > 1) {
                Text(
                    "${pager.currentPage + 1}/${children.size}",
                    Modifier.padding(12.dp).background(Color.Black.copy(alpha = 0.55f), CircleShape).padding(horizontal = 10.dp, vertical = 3.dp),
                    color = Color.White, fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.SemiBold,
                )
            }
        }
        return
    }
    val width = w.getInt("width").dp
    Row(
        // La place de l'anneau autour des photos rondes.
        modifier.fillMaxWidth().holds().horizontalScroll(rememberScrollState()).padding(horizontal = LocalSide.current, vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        CompositionLocalProvider(LocalSide provides 0.dp) { children.forEach { item(it, Modifier.width(width)) } }
    }
}

// Vidéos qui se lancent toutes seules

/**
 * Lit une vidéo au fur et à mesure qu'elle arrive, sans l'attendre en entier.
 * Ce qui est déjà vu reste un moment sur le téléphone.
 */
@SuppressLint("ViewConstructor")
@androidx.annotation.OptIn(UnstableApi::class)
private class FilmView(context: Context, val fill: Boolean) : TextureView(context), Player.Listener {
    private var player: ExoPlayer? = null
    private var wanted = false
    private var quiet = true
    private var hidden = false
    private var size = VideoSize.UNKNOWN
    var onReady: () -> Unit = {}
    var onFail: () -> Unit = {}

    fun open(path: String) {
        close()
        // Une petite avance suffit pour démarrer ; la réserve grandit pendant la lecture.
        val reserve = DefaultLoadControl.Builder().setBufferDurationsMs(10_000, 20_000, 700, 1_500).build()
        val fresh = ExoPlayer.Builder(context).setLoadControl(reserve)
            .setMediaSourceFactory(DefaultMediaSourceFactory(Films.source(context, path))).build()
        player = fresh
        fresh.addListener(this)
        fresh.setVideoTextureView(this)
        fresh.repeatMode = Player.REPEAT_MODE_ONE
        fresh.setMediaItem(MediaItem.fromUri(if (remote(path)) Uri.parse(path) else Uri.fromFile(File(path))))
        fresh.prepare()
        apply()
    }

    fun play(on: Boolean, muted: Boolean) {
        wanted = on
        quiet = muted
        apply()
    }

    private fun apply() {
        val p = player ?: return
        p.volume = if (quiet) 0f else 1f
        p.playWhenReady = wanted && !hidden
    }

    override fun onRenderedFirstFrame() = onReady()

    override fun onPlayerError(error: PlaybackException) {
        close()
        onFail()
    }

    override fun onVideoSizeChanged(videoSize: VideoSize) {
        size = videoSize
        fit()
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        fit()
    }

    /** Remplit le cadre, ou montre toute la vidéo, sans la déformer. */
    private fun fit() {
        val (vw, vh) = size.width * size.pixelWidthHeightRatio to size.height.toFloat()
        if (vw == 0f || vh == 0f || width == 0 || height == 0) return
        val (x, y) = width / vw to height / vh
        // Filmée debout, elle remplit aussi le cadre, sans bande noire ; couchée, on la montre entière.
        val scale = if (fill || vh >= vw * 1.5f) maxOf(x, y) else minOf(x, y)
        setTransform(Matrix().apply { setScale(vw * scale / width, vh * scale / height, width / 2f, height / 2f) })
    }

    fun close() {
        player?.release()
        player = null
    }

    override fun onWindowVisibilityChanged(visibility: Int) {
        super.onWindowVisibilityChanged(visibility)
        hidden = visibility != VISIBLE
        apply()
    }
}

/** `load` à faux : la vidéo attend son tour, pour laisser la connexion à celle qu'on regarde. */
@Composable
fun Film(src: String, playing: Boolean, muted: Boolean, fill: Boolean, modifier: Modifier, load: Boolean = true, onReady: () -> Unit = {}) {
    val context = LocalContext.current
    var ready by remember(src) { mutableStateOf(false) }
    var tries by remember(src) { mutableIntStateOf(0) }
    val told by rememberUpdatedState(onReady)
    val path by produceState<String?>(null, src, tries, load) { if (load && value == null || tries > 0) value = Films.path(context, src) }
    Box(modifier.background(Color.Black)) {
        key(src) {
            AndroidView(
                factory = { FilmView(it, fill) },
                modifier = Modifier.fillMaxSize().semantics { contentDescription = say("Video", "Vidéo") },
                onRelease = { it.close() },
                update = { view ->
                    val turn = tries
                    view.onReady = {
                        ready = true
                        told()
                    }
                    view.onFail = {
                        // Un réseau qui coupe ce chemin : le suivant prend la relève.
                        if (turn < 2 && remote(src)) {
                            Network.next(src, Network.path(src))
                            tries = turn + 1
                        } else {
                            ready = true
                            told()
                        }
                    }
                    path?.let { if (view.tag != turn to it) { view.tag = turn to it; view.open(it) } }
                    view.play(playing, muted)
                },
            )
        }
        if (!ready) CircularProgressIndicator(Modifier.size(34.dp).align(Alignment.Center), color = Color.White.copy(alpha = 0.8f), strokeWidth = 3.dp)
    }
}

/** Vidéo dans une page : elle joue sans le son dès qu'on la voit. */
@Composable
fun QuietVideo(w: JSONObject, modifier: Modifier, radius: Dp) {
    var seen by remember { mutableStateOf(false) }
    var muted by remember { mutableStateOf(true) }
    var bursts by remember { mutableIntStateOf(0) }
    val twice = w.id("double")
    val box = if (w.has("ratio")) Modifier.aspectRatio(w.getDouble("ratio").toFloat()) else Modifier.height(w.getInt("height").dp)
    Box(
        modifier.fillMaxWidth().then(box).clip(RoundedCornerShape(radius))
            .onGloballyPositioned { seen = it.isAttached && it.boundsInWindow().height > it.size.height * 0.5f }
            .touches(w, w.id("click")?.let { { Bridge.click(it) } }, twice?.let { { bursts++; Bridge.click(it) } }),
    ) {
        Film(w.getString("src"), seen, muted, true, Modifier.fillMaxSize())
        Box(
            Modifier.align(Alignment.BottomEnd).padding(6.dp).size(46.dp).clip(CircleShape).clickable { muted = !muted }
                .semantics { contentDescription = if (muted) say("Turn sound on", "Mettre le son") else say("Turn sound off", "Couper le son") },
            contentAlignment = Alignment.Center,
        ) {
            Box(Modifier.size(34.dp).background(Color.Black.copy(alpha = 0.5f), CircleShape), contentAlignment = Alignment.Center) {
                Icon(icon(if (muted) MUTE else LOUD), null, Modifier.size(17.dp), tint = Color.White)
            }
        }
        Burst(bursts, Modifier.align(Alignment.Center))
    }
}

/** Une vidéo par écran, qu'on fait défiler vers le haut. */
@Composable
fun Reels(w: JSONObject, place: String, top: Dp, bottom: Dp, modifier: Modifier, words: @Composable (JSONObject) -> Unit) {
    val items = w.nodes()
    val first = remember { if (Places.back) (Places.pages[place] ?: 0).coerceIn(0, (items.size - 1).coerceAtLeast(0)) else 0 }
    val shown = rememberPagerState(first) { items.size }
    LaunchedEffect(shown.currentPage) { Places.pages[place] = shown.currentPage }
    var muted by remember { mutableStateOf(true) }
    // La dernière vidéo prête : la suivante se prépare seulement après elle.
    var loaded by remember { mutableIntStateOf(-1) }
    VerticalPager(shown, modifier.background(Color.Black), beyondViewportPageCount = 1) { i ->
        val reel = items.getOrNull(i) ?: return@VerticalPager
        var paused by remember { mutableStateOf(false) }
        var bursts by remember { mutableIntStateOf(0) }
        var ready by remember { mutableStateOf(false) }
        val twice = reel.id("double")
        Box(
            Modifier.fillMaxSize().touches(reel, { paused = !paused }, twice?.let { { bursts++; Bridge.click(it) } }),
        ) {
            val here = shown.settledPage == i
            Film(
                reel.getString("src"), here && !paused, muted, false, Modifier.fillMaxSize(),
                load = here || shown.targetPage == i || i == shown.settledPage + 1 && loaded == shown.settledPage,
            ) { ready = true }
            LaunchedEffect(ready, here) { if (ready && here) loaded = i }
            if (paused) Icon(icon("M8 5v14l11-7z"), say("Paused", "En pause"), Modifier.size(78.dp).align(Alignment.Center), tint = Color.White.copy(alpha = 0.8f))
            Burst(bursts, Modifier.align(Alignment.Center))
            CompositionLocalProvider(LocalContentColor provides Color.White) {
                Column(
                    Modifier.align(Alignment.BottomStart).padding(start = 14.dp, end = 76.dp, bottom = bottom + 12.dp)
                        .fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(Color.Black.copy(alpha = 0.45f)).padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) { CompositionLocalProvider(LocalHeading provides 150) { reel.nodes().forEach { words(it) } } }
                Column(
                    Modifier.align(Alignment.BottomEnd).padding(end = 8.dp, bottom = bottom + 12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    reel.nodes("actions").forEach { a ->
                        ReelButton(a.getString("icon"), a.getString("label"), a.on("active")) { Bridge.click(a.id("click")) }
                    }
                }
                // Le son, en haut : loin des gestes du pouce.
                Box(
                    Modifier.align(Alignment.TopEnd).padding(top = top + 12.dp, end = 12.dp).size(44.dp).clip(CircleShape).background(Color.Black.copy(alpha = 0.45f))
                        .clickable { muted = !muted }.semantics { contentDescription = if (muted) say("Turn sound on", "Mettre le son") else say("Turn sound off", "Couper le son") },
                    contentAlignment = Alignment.Center,
                ) { Icon(icon(if (muted) MUTE else LOUD), null, Modifier.size(22.dp), tint = Color.White) }
            }
        }
    }
}

@Composable
private fun ReelButton(path: String, label: String, active: Boolean, click: () -> Unit) {
    Column(
        Modifier.width(58.dp).heightIn(min = 54.dp).clip(RoundedCornerShape(14.dp)).clickable { click() },
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center,
    ) {
        Icon(icon(path, active), null, Modifier.size(29.dp), tint = if (active) MaterialTheme.colorScheme.primary else Color.White)
        Text(label, fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
    }
}

// Par-dessus l'écran

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sheet(w: JSONObject, item: @Composable (JSONObject) -> Unit) {
    if (!w.has("sheet")) return
    val colors = MaterialTheme.colorScheme
    val close by rememberUpdatedState(w.id("sheet_close"))
    val whole = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet({ Bridge.click(close) }, sheetState = whole, containerColor = colors.surface, contentColor = colors.onSurface) {
        Column(
            Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(start = 18.dp, end = 18.dp, bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) { CompositionLocalProvider(LocalInSheet provides true) { w.nodes("sheet").forEach { item(it) } } }
    }
}

@Composable
fun Notice(text: String, modifier: Modifier) {
    if (text.isEmpty()) return
    val dark = MaterialTheme.colorScheme.background.red < 0.5f
    Surface(
        modifier.semantics { liveRegion = LiveRegionMode.Polite }, shape = RoundedCornerShape(16.dp), shadowElevation = 8.dp,
        color = if (dark) Color(0xFFF1F1F1) else Color(0xFF1F1F1F), contentColor = if (dark) Color(0xFF161616) else Color.White,
    ) { Text(text, Modifier.padding(horizontal = 18.dp, vertical = 12.dp), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.SemiBold) }
}

/** Les onglets du bas, dans une barre arrondie qui flotte. */
@Composable
fun FloatingTabs(tabs: List<JSONObject>, over: Boolean, again: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    // Au plus près des trois boutons d'Android ; avec les gestes, la barre descend un peu dans leur marge.
    val below = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    Box(Modifier.fillMaxWidth()) {
    // Derrière les trois boutons, un fond plein : la page ne passe pas dessous, sauf une vidéo en grand.
    if (below > 32.dp && !over) Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(below).background(colors.background))
    Surface(
        Modifier.padding(start = 14.dp, end = 14.dp, bottom = if (below > 32.dp) below + 3.dp else maxOf(below - 10.dp, 8.dp)).fillMaxWidth().height(62.dp),
        shape = RoundedCornerShape(32.dp), color = colors.surface.copy(alpha = 0.95f), shadowElevation = 10.dp,
        border = BorderStroke(0.8.dp, colors.outlineVariant),
    ) {
        Row(Modifier.padding(horizontal = 6.dp)) {
            tabs.forEach { t ->
                val here = t.getBoolean("selected")
                val badge = t.getInt("badge")
                val ink = if (here) colors.primary else colors.onSurfaceVariant
                Column(
                    Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(26.dp))
                        .clickable {
                            if (here) again()
                            Bridge.click(t.id("click"))
                        }
                        .semantics { selected = here },
                    horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp, Alignment.CenterVertically),
                ) {
                    Box {
                        Icon(icon(t.getString("icon")), null, Modifier.size(23.dp), tint = ink)
                        if (badge > 0) Dot("$badge", Modifier.align(Alignment.TopEnd).offset(x = 12.dp, y = (-5).dp))
                    }
                    Text(t.getString("label"), color = ink, fontSize = 10.5.sp, lineHeight = 14.sp, fontWeight = FontWeight.Medium, maxLines = 1)
                }
            }
        }
    }
    }
}

/** L'attente en bas d'une liste : apparaître suffit à demander la suite. */
@Composable
fun Waiting(w: JSONObject, modifier: Modifier) {
    val seen by rememberUpdatedState(w.id("seen"))
    var asked by remember { mutableStateOf(false) }
    Box(
        modifier.fillMaxWidth().padding(14.dp).onGloballyPositioned {
            if (!asked && seen != null && it.isAttached && it.boundsInWindow().height > 0) {
                asked = true
                Bridge.onMain { Bridge.click(seen) }
            }
        },
        contentAlignment = Alignment.Center,
    ) { CircularProgressIndicator(Modifier.size(34.dp), strokeWidth = 3.dp) }
}
