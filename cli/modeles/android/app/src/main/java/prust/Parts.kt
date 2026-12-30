package prust

import androidx.compose.animation.core.LinearOutSlowInEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

/** La couleur d'accent, très claire, posée sur le fond des cartes. */
@Composable
fun tinted(part: Float = 0.13f): Color = with(MaterialTheme.colorScheme) { primary.copy(alpha = part).compositeOver(surface) }

/** Une photo ronde, ou la première lettre du nom quand elle manque. */
@Composable
fun Face(photo: String, name: String, size: Dp, modifier: Modifier = Modifier) {
    Box(modifier.size(size).clip(CircleShape).background(tinted()), contentAlignment = Alignment.Center) {
        if (photo.isEmpty()) Letter(name, size) else Photo(photo, false, Modifier.fillMaxSize())
    }
}

@Composable
fun Letter(name: String, size: Dp) {
    Text(
        name.trim().take(1).uppercase(), color = MaterialTheme.colorScheme.primary, fontSize = (size.value * 0.4f).coerceIn(9f, 40f).sp,
        lineHeight = (size.value * 0.5f).coerceIn(11f, 48f).sp, fontWeight = FontWeight.Bold,
    )
}

/** La grande image en haut d'une page, avec la photo ronde qui dépasse dessous. */
@Composable
fun Banner(w: JSONObject, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val cover = w.optString("cover")
    Box(modifier.fillMaxWidth().height(244.dp)) {
        Box(Modifier.fillMaxWidth().height(192.dp).background(Brush.linearGradient(listOf(Color(0xFF141414), Color(0xFF262626))))) {
            if (cover.isNotEmpty()) Photo(cover, false, Modifier.fillMaxSize())
        }
        Box(
            Modifier.align(Alignment.BottomStart).padding(start = 12.dp).size(112.dp).background(colors.background, CircleShape),
            contentAlignment = Alignment.Center,
        ) { Face(w.optString("photo"), w.optString("name"), 104.dp) }
    }
}

/** De petites photos qui se chevauchent, puis une phrase. */
@Composable
fun People(w: JSONObject, modifier: Modifier) {
    val click = w.id("click")
    val back = MaterialTheme.colorScheme.background
    Row(
        modifier.clip(RoundedCornerShape(8.dp)).clickable(enabled = click != null) { Bridge.click(click) }.heightIn(min = 26.dp),
        horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy((-7).dp)) {
            w.nodes().forEach { Face(it.optString("photo"), it.optString("name"), 21.dp, Modifier.border(1.5.dp, back, CircleShape)) }
        }
        Text(
            w.getString("value"), fontSize = 12.5.sp, lineHeight = 17.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
            overflow = TextOverflow.Ellipsis, color = LocalContentColor.current.copy(alpha = 0.74f),
        )
    }
}

/** Les badges de couleur après un nom. */
@Composable
fun Badges(colors: String, size: Dp) {
    Row {
        colors.split(',').forEach { Icon(icon(BADGE_LINE), say("Verified", "Certifié"), Modifier.size(size), tint = hex(it)) }
    }
}

// Calendrier

@Composable
fun MonthBox(w: JSONObject, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Turn("M15.41 7.41L14 6l-6 6 6 6 1.41-1.41L10.83 12z", say("Previous month", "Mois précédent"), w.id("previous"))
            Text(w.getString("title"), Modifier.weight(1f), textAlign = TextAlign.Center, style = style("button"))
            Turn("M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z", say("Next month", "Mois suivant"), w.id("next"))
        }
        Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            say("MTWTFSS", "LMMJVSD").forEach {
                Text(
                    "$it", Modifier.weight(1f), textAlign = TextAlign.Center, fontSize = 12.sp, lineHeight = 18.sp, fontWeight = FontWeight.SemiBold,
                    color = colors.onSurfaceVariant,
                )
            }
        }
        val days: List<JSONObject?> = List(w.getInt("offset")) { null } + w.nodes()
        days.chunked(7).forEachIndexed { line, week ->
            Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                week.forEachIndexed { i, day -> Day(day, line * 7 + i - w.getInt("offset") + 1, Modifier.weight(1f)) }
                repeat(7 - week.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

@Composable
private fun Turn(path: String, label: String, click: Int?) {
    IconButton({ Bridge.click(click) }, Modifier.semantics { contentDescription = label }, enabled = click != null) {
        Icon(icon(path), null, Modifier.size(22.dp))
    }
}

@Composable
private fun Day(day: JSONObject?, number: Int, modifier: Modifier) {
    if (day == null) return Spacer(modifier)
    val colors = MaterialTheme.colorScheme
    val click = day.id("click")
    val look = day.getString("look")
    val shape = RoundedCornerShape(10.dp)
    val fill = when (look) {
        "selected" -> fill()
        "free" -> tinted(0.16f)
        "plain" -> Color.Transparent
        else -> colors.onSurface.copy(alpha = 0.05f)
    }
    val ink = when (look) {
        "selected" -> onFill()
        "free" -> colors.primary
        "plain" -> colors.onSurface
        else -> colors.onSurface.copy(alpha = 0.38f)
    }
    Box(
        modifier.height(42.dp).clip(shape).background(fill)
            .then(if (look == "plain") Modifier.border(1.dp, colors.outline, shape) else Modifier)
            .clickable(enabled = click != null) { Bridge.click(click) },
        contentAlignment = Alignment.Center,
    ) {
        Text(
            "$number", color = ink, fontSize = 14.sp, fontWeight = if (look == "past" || look == "closed") FontWeight.Medium else FontWeight.Bold,
            textDecoration = if (look == "closed") TextDecoration.LineThrough else null,
        )
    }
}

/** Une courbe simple, avec le début et la fin écrits dessous. */
@Composable
fun Curve(w: JSONObject, modifier: Modifier) {
    val values = remember(w.getString("values")) { w.getString("values").split(' ').mapNotNull { it.toFloatOrNull() } }
    val line = MaterialTheme.colorScheme.primary
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Canvas(Modifier.fillMaxWidth().height(110.dp)) {
            if (values.isEmpty()) return@Canvas
            val top = maxOf(1f, values.max())
            val points = values.mapIndexed { i, v ->
                Offset(size.width * i / maxOf(1, values.size - 1), size.height - v / top * (size.height - 8.dp.toPx()))
            }
            val path = Path().apply { points.forEachIndexed { i, p -> if (i == 0) moveTo(p.x, p.y) else lineTo(p.x, p.y) } }
            val area = Path().apply {
                addPath(path)
                lineTo(size.width, size.height)
                lineTo(0f, size.height)
                close()
            }
            drawPath(area, line.copy(alpha = 0.14f))
            drawPath(path, line, style = Stroke(2.dp.toPx(), join = StrokeJoin.Round))
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            for (name in listOf("from", "to")) {
                Text(w.getString(name), fontSize = 11.sp, lineHeight = 15.sp, color = LocalContentColor.current.copy(alpha = 0.7f))
            }
        }
    }
}

// Stories

/** Une story sur tout l'écran. Elle avance seule, et s'arrête tant que le doigt reste posé. */
@Composable
fun StoryView(w: JSONObject, paused: Boolean, item: @Composable (JSONObject) -> Unit) {
    val photo = w.optString("photo")
    val video = w.optString("video")
    val index = w.getInt("index")
    val count = w.getInt("count")
    val seconds = w.getDouble("seconds").toFloat()
    val next by rememberUpdatedState(w.id("next"))
    val previous by rememberUpdatedState(w.id("previous"))
    val waiting by rememberUpdatedState(paused)
    var held by remember { mutableStateOf(false) }
    var done by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(index, photo, video, w.getString("text")) {
        done = 0f
        var last = withFrameNanos { it }
        while (done < 1f) {
            withFrameNanos { now ->
                if (!held && !waiting) done += (now - last) / 1e9f / seconds
                last = now
            }
        }
        Bridge.click(next)
    }
    Box(
        Modifier.fillMaxSize().background(hex(w.getString("background"))).pointerInput(Unit) {
            detectTapGestures(
                onPress = {
                    held = true
                    tryAwaitRelease()
                    held = false
                },
                onLongPress = {},
                onTap = { Bridge.click(if (it.x < size.width * 0.35f) previous else next) },
            )
        },
    ) {
        if (video.isNotEmpty()) Film(video, !held && !paused, false, false, Modifier.fillMaxSize())
        else if (photo.isNotEmpty()) Photo(photo, false, Modifier.fillMaxSize())
        val alone = photo.isEmpty() && video.isEmpty()
        val shade = Color.Black.copy(alpha = 0.55f)
        if (!alone) {
            Box(Modifier.fillMaxWidth().height(150.dp).background(Brush.verticalGradient(listOf(shade, Color.Transparent))))
            Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(230.dp).background(Brush.verticalGradient(listOf(Color.Transparent, shade))))
        }
        CompositionLocalProvider(LocalContentColor provides Color.White, LocalHeading provides 150) {
            val text = w.getString("text")
            if (alone) {
                Text(
                    text, Modifier.align(Alignment.Center).padding(horizontal = 30.dp), textAlign = TextAlign.Center, fontSize = 26.sp, lineHeight = 34.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            Column(Modifier.statusBarsPadding().padding(horizontal = 12.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    repeat(count) { i ->
                        val part = if (i < index) 1f else if (i == index) done.coerceIn(0f, 1f) else 0f
                        Box(Modifier.weight(1f).height(3.dp).clip(CircleShape).background(Color.White.copy(alpha = 0.35f))) {
                            Box(Modifier.fillMaxWidth(part).fillMaxHeight().background(Color.White))
                        }
                    }
                }
                w.nodes("top").forEach { item(it) }
            }
            Column(
                Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(horizontal = 16.dp, vertical = 14.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (!alone && text.isNotEmpty()) Text(text, fontSize = 16.sp, lineHeight = 22.sp, fontWeight = FontWeight.SemiBold)
                w.nodes("bottom").forEach { item(it) }
            }
        }
    }
}

/// La langue des mots de P-Rust (« Retour », « Afficher »…). Vide : celle du téléphone.
private const val LANGUAGE = "@LANGUE@"

fun say(en: String, fr: String) = if (LANGUAGE.ifEmpty { java.util.Locale.getDefault().language } == "fr") fr else en

/// Ce que montre un choix encore vide, quand l'application ne l'a pas dit.
fun hint(text: String) = when (text) {
    "@choose" -> say("Choose", "Choisir")
    "@date" -> say("Choose a date", "Choisir une date")
    "@time" -> say("Choose a time", "Choisir une heure")
    else -> text
}

// Appel vocal

@Composable
fun CallPage(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    val glow = fill().copy(alpha = 0.2f).compositeOver(colors.background)
    val waiting = w.on("waiting")
    Column(
        Modifier.fillMaxSize().background(colors.background)
            .background(Brush.verticalGradient(listOf(glow, colors.background)))
            .systemBarsPadding().padding(horizontal = 24.dp).padding(bottom = 36.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(Modifier.weight(0.5f))
        Box(contentAlignment = Alignment.Center) {
            if (waiting) Waves(136.dp)
            Face(w.optString("photo"), w.getString("name"), 136.dp)
        }
        Spacer(Modifier.height(28.dp))
        Text(w.getString("name"), fontSize = 27.sp, lineHeight = 34.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, color = colors.onBackground)
        Spacer(Modifier.height(8.dp))
        Text(w.getString("status"), fontSize = 17.sp, textAlign = TextAlign.Center, color = colors.onBackground.copy(alpha = 0.72f))
        Spacer(Modifier.weight(1f))
        Row(Modifier.widthIn(max = 340.dp).fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
            w.nodes("buttons").forEach { CallKey(it) }
        }
    }
}

@Composable
private fun Waves(size: Dp) {
    val color = fill()
    val step by rememberInfiniteTransition(label = "waves").animateFloat(0f, 1f, infiniteRepeatable(tween(1800, easing = LinearOutSlowInEasing)), label = "wave")
    Canvas(Modifier.size(size)) { drawCircle(color.copy(alpha = 0.4f * (1f - step)), this.size.minDimension / 2 + 46.dp.toPx() * step) }
}

@Composable
private fun CallKey(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    val on = w.on("on")
    val tint = w.optString("tint")
    val click by rememberUpdatedState(w.id("click"))
    val back = if (tint.isNotEmpty()) hex(tint) else if (on) colors.onBackground else colors.onBackground.copy(alpha = 0.11f)
    val ink = if (tint.isNotEmpty()) Color.White else if (on) colors.background else colors.onBackground
    Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.widthIn(min = 84.dp)) {
        Box(
            Modifier.size(66.dp).clip(CircleShape).background(back).clickable { Bridge.click(click) }
                .semantics { contentDescription = w.getString("label") },
            contentAlignment = Alignment.Center,
        ) { Icon(icon(w.getString("icon")), null, Modifier.size(27.dp), tint = ink) }
        Spacer(Modifier.height(9.dp))
        Text(w.getString("label"), fontSize = 13.sp, fontWeight = FontWeight.Medium, color = colors.onBackground)
    }
}
