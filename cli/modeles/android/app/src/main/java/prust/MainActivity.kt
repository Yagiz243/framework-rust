package prust

import android.os.Build
import android.os.Bundle
import android.text.format.DateUtils
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    private lateinit var device: Device

    override fun onDestroy() {
        if (Bridge.device === device) Bridge.device = null
        super.onDestroy()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= 29) window.isNavigationBarContrastEnforced = false
        device = Device(this)
        Bridge.device = device
        Bridge.start(applicationContext)
        setContent {
            val state = Bridge.state
            RustTheme(state.getJSONObject("theme")) { Root(state.getJSONObject("root")) }
        }
    }
}

// Lecture de la description envoyée par Rust

/** L'identifiant d'une action, ou null si Rust n'en a pas donné. */
fun JSONObject.id(name: String): Int? = if (isNull(name)) null else getInt(name)

private fun hex(value: String) = Color(android.graphics.Color.parseColor(value))

private fun JSONObject.nodes(name: String = "children"): List<JSONObject> {
    val array = getJSONArray(name)
    return List(array.length()) { array.getJSONObject(it) }
}

/** Vrai pour ce qui garde sa taille dans une ligne. */
private fun JSONObject.fixed() = when (getString("type")) {
    "stepper", "tag", "avatar", "icon_button", "time" -> true
    "picture", "photo" -> getInt("size") > 0
    else -> false
}

// Thème

private val LocalRadius = staticCompositionLocalOf { 20 }
private val LocalFont = staticCompositionLocalOf<FontFamily> { FontFamily.Default }

/** Dans un écran, les colonnes s'alignent à gauche ; sinon elles sont centrées. */
private val LocalInScreen = staticCompositionLocalOf { false }

private val Figtree = FontFamily(
    Font(R.font.figtree_400, FontWeight.Normal),
    Font(R.font.figtree_600, FontWeight.SemiBold),
    Font(R.font.figtree_700, FontWeight.Bold),
    Font(R.font.figtree_800, FontWeight.ExtraBold),
)

@Composable
private fun RustTheme(theme: JSONObject, content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val c = theme.getJSONObject(if (dark) "dark" else "light")
    fun color(name: String) = hex(c.getString(name))
    val text = color("text")
    val accent = color("accent")
    val background = color("background")
    val colors = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = accent,
        onPrimary = color("on_accent"),
        // Grands aplats : la couleur vive fatigue les yeux en mode sombre.
        primaryContainer = if (dark) accent.copy(alpha = 0.24f).compositeOver(background) else accent,
        onPrimaryContainer = if (dark) text else color("on_accent"),
        background = background,
        onBackground = text,
        surface = color("surface"),
        onSurface = text,
        onSurfaceVariant = text.copy(alpha = 0.7f),
        outline = text.copy(alpha = 0.16f),
        outlineVariant = text.copy(alpha = 0.12f),
        error = hex(if (dark) "#ffb4ab" else "#b3261e"),
    )
    val font = when (theme.getString("font")) {
        "serif" -> FontFamily.Serif
        "mono" -> FontFamily.Monospace
        else -> Figtree
    }
    CompositionLocalProvider(LocalRadius provides theme.getInt("radius"), LocalFont provides font) {
        MaterialTheme(colorScheme = colors) {
            ProvideTextStyle(style("body"), content)
        }
    }
}

@Composable
fun style(name: String): TextStyle {
    fun make(size: Int, line: Int, weight: FontWeight, spacing: Double = 0.0) = TextStyle(
        fontSize = size.sp, lineHeight = line.sp, fontWeight = weight, letterSpacing = spacing.em,
    )
    val base = when (name) {
        "display" -> make(150, 155, FontWeight.ExtraBold, -0.05)
        "brand" -> make(42, 46, FontWeight.ExtraBold, -0.03)
        "title" -> make(28, 33, FontWeight.ExtraBold, -0.02)
        "section" -> make(20, 26, FontWeight.Bold, -0.01)
        "heading" -> make(18, 23, FontWeight.Bold, -0.01)
        "strong" -> make(19, 25, FontWeight.ExtraBold)
        "button" -> make(16, 22, FontWeight.Bold)
        "label" -> make(16, 22, FontWeight.SemiBold)
        "small" -> make(14, 19, FontWeight.SemiBold)
        "caption" -> make(14, 20, FontWeight.Normal)
        "error" -> make(15, 21, FontWeight.SemiBold)
        else -> make(16, 24, FontWeight.Normal)
    }
    return base.copy(fontFamily = LocalFont.current)
}

/** Des icônes claires ou sombres dans la barre d'état, selon ce qu'il y a dessous. */
@Composable
private fun SystemBars(top: Color, bottom: Color) {
    val view = LocalView.current
    val window = (view.context as ComponentActivity).window
    SideEffect {
        WindowCompat.getInsetsController(window, view).apply {
            isAppearanceLightStatusBars = top.luminance() > 0.5f
            isAppearanceLightNavigationBars = bottom.luminance() > 0.5f
        }
    }
}

// Dessins

@Composable
fun icon(path: String): ImageVector = remember(path) {
    ImageVector.Builder(defaultWidth = 24.dp, defaultHeight = 24.dp, viewportWidth = 24f, viewportHeight = 24f)
        .addPath(addPathNodes(path), fill = SolidColor(Color.Black)).build()
}

@Composable
private fun Art(art: JSONObject, modifier: Modifier) {
    val vector = remember(art.toString()) {
        val w = art.getDouble("width").toFloat()
        val h = art.getDouble("height").toFloat()
        val builder = ImageVector.Builder(
            defaultWidth = w.dp, defaultHeight = h.dp, viewportWidth = w, viewportHeight = h,
        )
        art.nodes("shapes").forEach { s ->
            val scale = s.getDouble("scale").toFloat()
            builder.addGroup(
                scaleX = scale, scaleY = scale,
                translationX = s.getDouble("x").toFloat(), translationY = s.getDouble("y").toFloat(),
            )
            builder.addPath(addPathNodes(s.getString("path")), fill = SolidColor(hex(s.getString("color"))))
            builder.clearGroup()
        }
        builder.build()
    }
    Image(vector, contentDescription = null, modifier)
}

private const val BACK = "M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20z"
private const val NEXT = "M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z"
private const val MORE = "M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6z"
private const val LESS = "M19 13H5v-2h14z"

@Composable
private fun RoundButton(path: String, label: String, onClick: () -> Unit) {
    Surface(onClick, Modifier.size(48.dp).semantics { contentDescription = label }, shape = CircleShape, color = MaterialTheme.colorScheme.surface) {
        Box(contentAlignment = Alignment.Center) { Icon(icon(path), null, Modifier.size(23.dp)) }
    }
}

// Écrans

@Composable
private fun Root(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    if (w.getString("type") == "screen") {
        // Un nouvel écran repart du haut et arrive avec une petite animation.
        key(w.getString("title"), w.has("cover")) {
            CompositionLocalProvider(LocalInScreen provides true) { Screen(w) }
        }
        return
    }
    SystemBars(colors.background, colors.background)
    Surface(Modifier.fillMaxSize(), color = colors.background) {
        Box(Modifier.safeDrawingPadding().padding(20.dp), contentAlignment = Alignment.Center) {
            Column(Modifier.widthIn(max = 400.dp).verticalScroll(rememberScrollState())) { Node(w) }
        }
    }
}

@Composable
private fun Screen(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    val back = w.id("back")
    val cover = w.optJSONObject("cover")
    val footer = w.nodes("footer")
    val tabs = w.nodes("tabs")
    val docked = footer.isNotEmpty() || tabs.isNotEmpty()
    val scroll = rememberScrollState()
    if (w.getBoolean("stick")) {
        // En bas à l'ouverture, puis à chaque nouvel élément et quand le clavier s'ouvre.
        val count = w.nodes().size
        val keyboard = WindowInsets.ime.getBottom(LocalDensity.current)
        LaunchedEffect(count, scroll.maxValue, keyboard > 0) { scroll.scrollTo(scroll.maxValue) }
    }
    val bubbles = w.nodes().any { it.getString("type") == "bubble" }
    val enter = remember { Animatable(0f) }
    LaunchedEffect(Unit) { enter.animateTo(1f, tween(280)) }
    val entering = Modifier.graphicsLayer {
        alpha = enter.value
        translationY = (1f - enter.value) * 12.dp.toPx()
    }
    SystemBars(
        if (cover != null) colors.primaryContainer else colors.background,
        if (docked) colors.surface else colors.background,
    )
    BackHandler(enabled = back != null) { Bridge.click(back) }
    w.optJSONObject("dialog")?.let { Question(it) }
    Scaffold(
        containerColor = colors.background,
        contentWindowInsets = WindowInsets(0, 0, 0, 0),
        topBar = { if (cover == null) TitleBar(w, back) },
        bottomBar = { if (docked) Dock(footer, tabs) },
    ) { bars ->
        Column(
            Modifier.padding(bars).consumeWindowInsets(bars).imePadding()
                .then(if (docked) Modifier else Modifier.navigationBarsPadding()).fillMaxSize()
                .verticalScroll(scroll),
        ) {
            if (cover != null) Cover(w, cover)
            val page = Modifier.fillMaxWidth().then(entering)
            Column(
                if (cover != null) {
                    page.offset(y = (-30).dp)
                        .background(colors.background, RoundedCornerShape(topStart = 30.dp, topEnd = 30.dp))
                        .padding(start = 20.dp, end = 20.dp, top = 28.dp)
                } else {
                    page.padding(start = 20.dp, end = 20.dp, top = 10.dp, bottom = 28.dp)
                },
                verticalArrangement = Arrangement.spacedBy(if (bubbles) 7.dp else 16.dp),
            ) {
                w.nodes().forEach { child ->
                    val section = child.getString("type") == "text" && child.getString("style") == "heading"
                    Node(child, if (section) Modifier.padding(top = 8.dp) else Modifier, section)
                }
            }
        }
    }
}

/** L'heure si c'est aujourd'hui, la date sinon. */
@Composable
private fun clock(at: Long): String {
    val context = LocalContext.current
    val millis = at * 1000
    return if (DateUtils.isToday(millis)) DateUtils.formatDateTime(context, millis, DateUtils.FORMAT_SHOW_TIME)
    else DateUtils.formatDateTime(context, millis, DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_ABBREV_ALL)
}

@Composable
private fun Question(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    AlertDialog(
        onDismissRequest = { Bridge.click(w.id("no")) },
        containerColor = colors.surface,
        titleContentColor = colors.onSurface,
        textContentColor = colors.onSurface,
        shape = RoundedCornerShape(LocalRadius.current.dp),
        title = { Text(w.getString("title"), style = style("section")) },
        text = { Text(w.getString("text"), style = style("body")) },
        confirmButton = {
            TextButton({ Bridge.click(w.id("yes")) }) { Text(w.getString("confirm"), style = style("button")) }
        },
        dismissButton = {
            TextButton({ Bridge.click(w.id("no")) }) { Text(w.getString("cancel"), style = style("button"), color = colors.onSurface) }
        },
    )
}

@Composable
private fun TitleBar(w: JSONObject, back: Int?) {
    val action = w.optJSONObject("action")
    val subtitle = w.getString("subtitle")
    Row(
        Modifier.statusBarsPadding().fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (back != null) RoundButton(BACK, "Retour") { Bridge.click(back) }
        Column(Modifier.weight(1f)) {
            Text(w.getString("title"), style = style("title"))
            if (subtitle.isNotEmpty()) {
                Text(subtitle, style = style("body"), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        if (action != null) {
            RoundButton(action.getString("icon"), action.getString("label")) { Bridge.click(action.id("click")) }
        }
    }
}

@Composable
private fun Cover(w: JSONObject, art: JSONObject) {
    Surface(Modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.primaryContainer) {
        Column(
            Modifier.statusBarsPadding().padding(start = 24.dp, end = 24.dp, top = 28.dp, bottom = 58.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            val ratio = (art.getDouble("width") / art.getDouble("height")).toFloat()
            Art(art, Modifier.widthIn(max = 290.dp).fillMaxWidth(0.84f).aspectRatio(ratio))
            Spacer(Modifier.height(20.dp))
            Text(w.getString("title"), style = style("brand"), textAlign = TextAlign.Center)
            Spacer(Modifier.height(6.dp))
            Text(w.getString("subtitle"), Modifier.graphicsLayer { alpha = 0.88f }, style = style("body"), textAlign = TextAlign.Center)
        }
    }
}

@Composable
private fun Dock(footer: List<JSONObject>, allTabs: List<JSONObject>) {
    val colors = MaterialTheme.colorScheme
    // Pendant la saisie, le bas de l'écran monte au-dessus du clavier et les onglets s'effacent.
    val typing = WindowInsets.ime.getBottom(LocalDensity.current) > 0
    val tabs = if (typing && footer.isNotEmpty()) emptyList() else allTabs
    Surface(color = colors.surface) {
        Column(if (footer.isNotEmpty()) Modifier.imePadding() else Modifier) {
            HorizontalDivider(color = colors.outlineVariant)
            if (footer.isNotEmpty()) {
                Column(
                    Modifier.then(if (tabs.isEmpty()) Modifier.navigationBarsPadding() else Modifier)
                        .padding(horizontal = 20.dp, vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) { footer.forEach { Node(it) } }
            }
            if (tabs.isNotEmpty()) {
                if (footer.isNotEmpty()) HorizontalDivider(color = colors.outlineVariant)
                NavigationBar(containerColor = colors.surface, tonalElevation = 0.dp) {
                    tabs.forEach { t ->
                        val selected = t.getBoolean("selected")
                        val badge = t.getInt("badge")
                        NavigationBarItem(
                            selected = selected,
                            onClick = { Bridge.click(t.id("click")) },
                            label = { Text(t.getString("label"), style = style("small").copy(fontSize = 12.5.sp)) },
                            icon = {
                                BadgedBox({
                                    if (badge > 0) {
                                        val dark = isSystemInDarkTheme()
                                        Badge(
                                            containerColor = hex(if (dark) "#ff8b78" else "#d43c2a"),
                                            contentColor = hex(if (dark) "#3a0a04" else "#ffffff"),
                                        ) { Text("$badge", style = style("small").copy(fontSize = 11.sp, lineHeight = 14.sp)) }
                                    }
                                }) { Icon(icon(t.getString("icon")), null) }
                            },
                            colors = NavigationBarItemDefaults.colors(
                                indicatorColor = colors.primary.copy(alpha = 0.13f),
                                selectedIconColor = colors.primary,
                                selectedTextColor = colors.primary,
                                unselectedIconColor = colors.onSurfaceVariant,
                                unselectedTextColor = colors.onSurfaceVariant,
                            ),
                        )
                    }
                }
            }
        }
    }
}

// Composants

@Composable
private fun Node(w: JSONObject, place: Modifier = Modifier, section: Boolean = false, gap: Dp? = null) {
    val modifier = place.then(entering(w))
    val colors = MaterialTheme.colorScheme
    val radius = LocalRadius.current
    val large = RoundedCornerShape(radius.dp)
    val medium = RoundedCornerShape((radius * 0.8f).dp)
    val inScreen = LocalInScreen.current
    when (w.getString("type")) {
        "column" -> Column(
            modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(gap ?: if (inScreen) 16.dp else 20.dp),
            horizontalAlignment = if (inScreen) Alignment.Start else Alignment.CenterHorizontally,
        ) { w.nodes().forEach { Node(it) } }

        "row" -> Row(
            modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            w.nodes().forEach { Node(it, if (it.fixed()) Modifier else Modifier.weight(1f), gap = gap ?: 2.dp) }
        }

        "list" -> Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            w.nodes().forEach { Node(it) }
        }

        "grid" -> Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            w.nodes().chunked(2).forEach { pair ->
                Row(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    pair.forEach { Node(it, Modifier.weight(1f)) }
                    if (pair.size == 1) Spacer(Modifier.weight(1f))
                }
            }
        }

        "loading" -> Box(modifier.fillMaxWidth().padding(14.dp), contentAlignment = Alignment.Center) {
            CircularProgressIndicator(Modifier.size(34.dp), strokeWidth = 3.5.dp, trackColor = colors.outlineVariant)
        }

        "divider" -> HorizontalDivider(modifier, color = colors.outlineVariant)

        "text" -> {
            val name = w.getString("style")
            val color = when (name) {
                "error" -> colors.error
                "caption" -> LocalContentColor.current.copy(alpha = 0.74f)
                else -> LocalContentColor.current
            }
            val center = w.getBoolean("center")
            Text(
                w.getString("value"),
                if (center) modifier.fillMaxWidth() else modifier,
                color = color,
                textAlign = if (center) TextAlign.Center else null,
                style = style(if (section) "section" else name),
            )
        }

        "pair" -> {
            val strong = w.getBoolean("strong")
            val type = style(if (strong) "strong" else "body")
            Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Text(
                    w.getString("label"), Modifier.weight(1f), style = type,
                    color = LocalContentColor.current.copy(alpha = if (strong) 1f else 0.78f),
                )
                Text(w.getString("value"), style = type)
            }
        }

        "tag" -> Text(
            w.getString("label"),
            modifier.background(colors.primary.copy(alpha = 0.13f), CircleShape).padding(horizontal = 11.dp, vertical = 4.dp),
            style = style("small").copy(fontSize = 13.sp),
        )

        "icon_button" -> {
            val click = w.id("click")
            val primary = w.getBoolean("primary")
            FilledIconButton(
                { Bridge.click(click) }, modifier.size(48.dp), enabled = click != null,
                colors = IconButtonDefaults.filledIconButtonColors(
                    containerColor = if (primary) colors.primary else colors.onSurface.copy(alpha = 0.07f),
                    contentColor = if (primary) colors.onPrimary else colors.onSurface,
                    disabledContainerColor = if (primary) colors.primary.copy(alpha = 0.4f) else colors.onSurface.copy(alpha = 0.05f),
                    disabledContentColor = if (primary) colors.onPrimary.copy(alpha = 0.8f) else colors.onSurface.copy(alpha = 0.4f),
                ),
            ) { Icon(icon(w.getString("icon")), w.getString("label"), Modifier.size(23.dp)) }
        }

        "bubble" -> {
            val mine = w.getBoolean("mine")
            val at = w.getLong("at")
            Box(modifier.fillMaxWidth(), contentAlignment = if (mine) Alignment.CenterEnd else Alignment.CenterStart) {
                Surface(
                    Modifier.fillMaxWidth(0.82f).wrapContentWidth(if (mine) Alignment.End else Alignment.Start),
                    shape = RoundedCornerShape(18.dp, 18.dp, if (mine) 5.dp else 18.dp, if (mine) 18.dp else 5.dp),
                    color = if (mine) colors.primary else colors.surface,
                    contentColor = if (mine) colors.onPrimary else colors.onSurface,
                ) {
                    Column(Modifier.padding(start = 13.dp, end = 13.dp, top = 9.dp, bottom = 7.dp), horizontalAlignment = Alignment.End) {
                        val inside = w.nodes()
                        if (inside.isNotEmpty()) {
                            Column(Modifier.width(250.dp).padding(bottom = 4.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                inside.forEach { Node(it) }
                            }
                        }
                        if (w.getString("text").isNotEmpty()) Text(w.getString("text"))
                        if (at > 0) {
                            val status = w.getInt("status")
                            // Coches lues : bleu clair sur une bulle foncée, bleu vif sur une bulle claire.
                            val read = hex(if (colors.onPrimary.luminance() > 0.5f) "#8fdcff" else "#0b45d8")
                            val ticks = buildAnnotatedString {
                                append(clock(at))
                                if (status > 0) append(" ")
                                withStyle(SpanStyle(color = if (status == 3) read else Color.Unspecified)) {
                                    append(if (status > 1) "✓✓" else if (status == 1) "✓" else "")
                                }
                            }
                            Text(ticks, style = style("caption").copy(fontSize = 12.sp, lineHeight = 16.sp), color = LocalContentColor.current.copy(alpha = 0.78f))
                        }
                    }
                }
            }
        }

        "time" -> Text(
            clock(w.getLong("at")), modifier,
            style = style("caption").copy(fontSize = 13.sp), color = LocalContentColor.current.copy(alpha = 0.7f),
        )

        "avatar" -> Box(
            modifier.size(64.dp).background(colors.primary, CircleShape).clearAndSetSemantics { },
            contentAlignment = Alignment.Center,
        ) { Text(w.getString("label"), color = colors.onPrimary, style = style("title").copy(fontSize = 23.sp)) }

        "picture" -> {
            val size = w.getInt("size")
            val tint = w.getString("background")
            val box = if (size > 0) modifier.size(size.dp) else modifier.fillMaxWidth().height(w.getInt("height").dp)
            Box(
                if (tint.isEmpty()) box else box.clip(RoundedCornerShape((radius * 0.72f).dp)).background(hex(tint)),
                contentAlignment = Alignment.Center,
            ) {
                val inner = if (size == 0) 14.dp else if (tint.isEmpty()) 0.dp else 9.dp
                Art(w.getJSONObject("art"), Modifier.fillMaxSize().padding(inner))
            }
        }

        "photo" -> {
            val size = w.getInt("size")
            val click = w.id("click")
            val whole = w.getBoolean("whole")
            val box = if (size > 0) modifier.size(size.dp) else modifier.fillMaxWidth().height(w.getInt("height").dp)
            Photo(
                w.getString("photo"), whole,
                box.clip(RoundedCornerShape((radius * 0.72f).dp)).background(if (whole) Color.Transparent else colors.surface)
                    .then(if (click != null) Modifier.clickable { Bridge.click(click) } else Modifier),
            )
        }

        "audio" -> AudioView(w, modifier)
        "video" -> VideoBox(w, modifier.clip(RoundedCornerShape((radius * 0.72f).dp)))
        "map" -> MapBox(w, modifier.clip(RoundedCornerShape((radius * 0.72f).dp)))

        "button" -> {
            val click = w.id("click")
            val size = modifier.fillMaxWidth().heightIn(min = 54.dp)
            val label: @Composable RowScope.() -> Unit = {
                Text(w.getString("label"), style = style("button"), textAlign = TextAlign.Center)
            }
            val padding = PaddingValues(horizontal = 14.dp, vertical = 10.dp)
            if (w.getBoolean("primary")) {
                Button(
                    { Bridge.click(click) }, size, enabled = click != null, shape = medium, contentPadding = padding,
                    colors = ButtonDefaults.buttonColors(
                        disabledContainerColor = colors.primary.copy(alpha = 0.4f),
                        disabledContentColor = colors.onPrimary.copy(alpha = 0.8f),
                    ),
                    content = label,
                )
            } else {
                val ink = LocalContentColor.current
                OutlinedButton(
                    { Bridge.click(click) }, size, enabled = click != null, shape = medium, contentPadding = padding,
                    border = BorderStroke(1.5.dp, ink.copy(alpha = if (click != null) 0.3f else 0.15f)),
                    colors = ButtonDefaults.outlinedButtonColors(
                        contentColor = ink, disabledContentColor = ink.copy(alpha = 0.45f),
                    ),
                    content = label,
                )
            }
        }

        "chips" -> Row(
            modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            w.nodes().forEach { c ->
                val selected = c.getBoolean("selected")
                Surface(
                    selected = selected, onClick = { Bridge.click(c.id("click")) }, modifier = Modifier.height(44.dp), shape = CircleShape,
                    color = if (selected) colors.primary else colors.surface,
                    contentColor = if (selected) colors.onPrimary else colors.onSurface,
                    border = if (selected) null else BorderStroke(1.dp, colors.outline),
                ) {
                    Box(Modifier.padding(horizontal = 18.dp), contentAlignment = Alignment.Center) {
                        Text(c.getString("label"), style = style("small").copy(fontSize = 15.sp))
                    }
                }
            }
        }

        "stepper" -> Row(
            modifier.background(colors.onSurface.copy(alpha = 0.07f), CircleShape),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val less = w.id("less")
            val more = w.id("more")
            IconButton({ Bridge.click(less) }, Modifier.size(44.dp), enabled = less != null) {
                Icon(icon(LESS), "Moins", Modifier.size(20.dp))
            }
            Text(w.getString("value"), Modifier.widthIn(min = 22.dp), textAlign = TextAlign.Center, style = style("button"))
            IconButton({ Bridge.click(more) }, Modifier.size(44.dp), enabled = more != null) {
                Icon(icon(MORE), "Plus", Modifier.size(20.dp))
            }
        }

        "text_field" -> Field(w, modifier, medium)

        "item" -> {
            val toggle = w.id("toggle")
            val click = w.id("click")
            Surface(modifier.fillMaxWidth(), shape = medium, color = colors.surface) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(
                        checked = w.getBoolean("checked"),
                        onCheckedChange = { Bridge.click(toggle) },
                        enabled = toggle != null,
                        colors = CheckboxDefaults.colors(uncheckedColor = colors.onSurfaceVariant),
                    )
                    Text(
                        w.getString("title"),
                        Modifier.weight(1f).clickable(enabled = click != null) { Bridge.click(click) }
                            .padding(top = 17.dp, bottom = 17.dp, end = 12.dp),
                    )
                }
            }
        }

        "menu_item" -> {
            val click = w.id("click")
            Surface({ Bridge.click(click) }, modifier.fillMaxWidth(), enabled = click != null, shape = medium, color = colors.surface) {
                Row(
                    Modifier.heightIn(min = 60.dp).padding(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(icon(w.getString("icon")), null, Modifier.size(23.dp))
                    Text(w.getString("label"), Modifier.weight(1f), style = style("label"))
                    Text(w.getString("detail"), color = colors.onSurfaceVariant)
                    Icon(icon(NEXT), null, tint = colors.onSurfaceVariant)
                }
            }
        }

        "switch" -> {
            val toggle = w.id("toggle")
            val checked = w.getBoolean("checked")
            Surface(modifier.fillMaxWidth(), shape = medium, color = colors.surface) {
                Row(
                    Modifier.toggleable(checked, enabled = toggle != null, role = Role.Switch) { Bridge.click(toggle) }
                        .heightIn(min = 60.dp).padding(horizontal = 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(w.getString("label"), Modifier.weight(1f), style = style("label"))
                    Switch(
                        checked, null, enabled = toggle != null,
                        colors = SwitchDefaults.colors(
                            uncheckedThumbColor = colors.onSurfaceVariant,
                            uncheckedBorderColor = colors.onSurfaceVariant,
                            uncheckedTrackColor = colors.surface,
                        ),
                    )
                }
            }
        }

        "checkbox" -> CheckLine(w, modifier, medium)

        "slider" -> SliderBox(w, modifier, medium)

        "select" -> SelectField(w, modifier, medium)

        "date_field" -> DateField(w, modifier, medium)

        "progress" -> ProgressBar(w, modifier)

        "reveal" -> Reveal(w, modifier) { w.nodes().forEach { Node(it) } }

        "card" -> {
            val click = w.id("click")
            val primary = w.getBoolean("primary")
            val color = if (primary) colors.primaryContainer else colors.surface
            val ink = if (primary) colors.onPrimaryContainer else colors.onSurface
            val shadow = if (primary) 0.dp else 1.dp
            val body: @Composable () -> Unit = {
                Column(
                    Modifier.padding(if (primary) 20.dp else 12.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) { w.nodes().forEach { Node(it, gap = if (primary) 10.dp else null) } }
            }
            if (click != null) {
                Surface({ Bridge.click(click) }, modifier.fillMaxWidth(), shape = large, color = color, contentColor = ink, shadowElevation = shadow, content = body)
            } else {
                Surface(modifier.fillMaxWidth(), shape = large, color = color, contentColor = ink, shadowElevation = shadow, content = body)
            }
        }
    }
}

@Composable
private fun Field(w: JSONObject, modifier: Modifier, shape: RoundedCornerShape) {
    val colors = MaterialTheme.colorScheme
    val multiline = w.getBoolean("multiline")
    val password = w.getBoolean("password")
    val submit = w.id("submit")
    val label = w.getString("label")
    val placeholder = w.getString("placeholder")
    val lead = w.getString("icon")
    var hidden by remember { mutableStateOf(password) }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(7.dp)) {
        if (label.isNotEmpty()) Text(label, style = style("small"))
        OutlinedTextField(
            value = w.getString("value"),
            onValueChange = { Bridge.input(w.id("input"), it) },
            modifier = Modifier.fillMaxWidth().semantics { if (label.isNotEmpty()) contentDescription = label },
            textStyle = style("body").copy(fontSize = 17.sp),
            singleLine = !multiline,
            minLines = if (multiline) 4 else 1,
            shape = shape,
            placeholder = if (placeholder.isEmpty()) null else ({ Text(placeholder, style = style("body").copy(fontSize = 17.sp)) }),
            leadingIcon = if (lead.isEmpty()) null else ({ Icon(icon(lead), null) }),
            trailingIcon = if (!password) null else ({
                TextButton({ hidden = !hidden }, Modifier.padding(end = 4.dp)) {
                    Text(if (hidden) "Afficher" else "Masquer", style = style("small"), color = colors.onSurface)
                }
            }),
            visualTransformation = if (hidden) PasswordVisualTransformation() else VisualTransformation.None,
            keyboardOptions = KeyboardOptions(
                capitalization = if (password) KeyboardCapitalization.None else KeyboardCapitalization.Sentences,
                keyboardType = if (password) KeyboardType.Password else KeyboardType.Text,
                imeAction = if (submit != null) ImeAction.Done else ImeAction.Default,
            ),
            keyboardActions = if (submit != null) KeyboardActions(onDone = { Bridge.click(submit) }) else KeyboardActions.Default,
            colors = OutlinedTextFieldDefaults.colors(
                focusedContainerColor = colors.surface,
                unfocusedContainerColor = colors.surface,
                focusedBorderColor = colors.primary,
                unfocusedBorderColor = colors.outline,
            ),
        )
    }
}
