package prust

import android.content.Intent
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
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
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
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    private lateinit var device: Device

    override fun onDestroy() {
        if (Bridge.device === device) Bridge.device = null
        super.onDestroy()
    }

    // Android peut fermer l'application pendant qu'on choisit un fichier ou qu'on répond à un appel.
    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("place", Bridge.place())
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        follow(intent)
    }

    private fun follow(intent: Intent?) {
        val again = (intent?.flags ?: 0) and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (intent == null || again) return
        // Une notification du serveur, touchée, donne son lien dans « link ».
        val link = if (intent.action == Intent.ACTION_VIEW) intent.dataString else intent.getStringExtra("link")
        link?.let { Bridge.link(it) }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= 29) window.isNavigationBarContrastEnforced = false
        device = Device(this)
        Bridge.device = device
        Bridge.start(applicationContext, savedInstanceState?.getString("place"))
        // Après une rotation, le lien a déjà été ouvert.
        if (savedInstanceState == null) follow(intent)
        setContent {
            val state = Bridge.state
            RustTheme(state.getJSONObject("theme")) { Root(state.getJSONObject("root")) }
        }
    }
}

// Lecture de la description envoyée par Rust

/** L'identifiant d'une action, ou null si Rust n'en a pas donné. */
fun JSONObject.id(name: String): Int? = if (!has(name) || isNull(name)) null else getInt(name)

fun hex(value: String) = Color(android.graphics.Color.parseColor(value))

fun JSONObject.nodes(name: String = "children"): List<JSONObject> {
    val array = optJSONArray(name) ?: return emptyList()
    return List(array.length()) { array.getJSONObject(it) }
}

/** Vrai pour ce qui garde sa taille dans une ligne. */
private fun JSONObject.fixed() = when (getString("type")) {
    "stepper", "tag", "avatar", "icon_button", "time" -> true
    "picture", "photo" -> getInt("size") > 0
    "button" -> on("small")
    "text" -> on("fit")
    else -> false
}

// Thème

val LocalRadius = staticCompositionLocalOf { 20 }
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
    val dark = if (theme.has("night")) theme.getBoolean("night") else isSystemInDarkTheme()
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
        else -> if (theme.optBoolean("system_font")) FontFamily.Default else Figtree
    }
    CompositionLocalProvider(
        LocalRadius provides theme.getInt("radius"), LocalFont provides font, LocalLook provides Look(theme),
    ) {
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
    val small = LocalLook.current.compact
    val heading = LocalHeading.current
    val base = if (small && name !in listOf("display", "brand", "strong")) when (name) {
        "title" -> make(24, 29, FontWeight.Bold, -0.01)
        "section" -> make(19, 24, FontWeight.Bold, -0.01)
        "heading" -> if (heading == 0) make(19, 24, FontWeight.Bold, -0.01) else TextStyle(
            fontSize = (heading / 10f).sp, lineHeight = (heading / 10f * 1.32f).sp, fontWeight = FontWeight.Bold,
        )
        "button", "label" -> make(15, 21, if (name == "button") FontWeight.Bold else FontWeight.SemiBold)
        "small" -> make(14, 19, FontWeight.SemiBold)
        "caption" -> make(13, 18, FontWeight.Normal)
        "error" -> make(14, 20, FontWeight.SemiBold)
        else -> make(15, 21, FontWeight.Normal)
    } else when (name) {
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
fun icon(path: String, filled: Boolean = false): ImageVector = remember(path, filled) {
    ImageVector.Builder(defaultWidth = 24.dp, defaultHeight = 24.dp, viewportWidth = 24f, viewportHeight = 24f)
        .run {
            // Un « ~ » devant : l'icône est dessinée au trait.
            if (path.startsWith("~")) {
                addPath(
                    addPathNodes(path.drop(1)), fill = if (filled) SolidColor(Color.Black) else null, stroke = SolidColor(Color.Black),
                    strokeLineWidth = 2f, strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round,
                )
            } else {
                addPath(addPathNodes(path), fill = SolidColor(Color.Black))
            }
        }.build()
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
    val border = if (LocalLook.current.pill) BorderStroke(1.dp, MaterialTheme.colorScheme.outline) else null
    Surface(
        onClick, Modifier.size(if (border != null) 44.dp else 48.dp).semantics { contentDescription = label },
        shape = CircleShape, color = MaterialTheme.colorScheme.surface, border = border,
    ) {
        Box(contentAlignment = Alignment.Center) { Icon(icon(path), null, Modifier.size(23.dp)) }
    }
}

// Écrans

@Composable
private fun Root(w: JSONObject) {
    val colors = MaterialTheme.colorScheme
    if (w.getString("type") == "screen") {
        // Un nouvel écran repart du haut et arrive avec une petite animation.
        val place = Places.of(w)
        key(place, w.has("cover")) {
            CompositionLocalProvider(LocalInScreen provides true) { Screen(w, place) }
        }
        SideEffect { Places.back = false }
        return
    }
    SystemBars(colors.background, colors.background)
    Surface(Modifier.fillMaxSize(), color = colors.background) {
        Box(Modifier.safeDrawingPadding().padding(20.dp), contentAlignment = Alignment.Center) {
            Column(Modifier.widthIn(max = 400.dp).verticalScroll(rememberScrollState())) { Node(w) }
        }
    }
}

/** Une publication : sa photo, double-touchée, dit qu'il peut y en avoir beaucoup. */
private fun heavy(w: JSONObject): Boolean = w.has("double") || w.has("seen") ||
    w.getString("type") != "strip" && w.nodes().any { heavy(it) }

private fun leave(back: Int?) {
    Places.back = true
    Bridge.click(back)
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
private fun Screen(w: JSONObject, place: String) {
    val colors = MaterialTheme.colorScheme
    val look = LocalLook.current
    val back = w.id("back")
    val cover = w.optJSONObject("cover")
    val footer = w.nodes("footer")
    val tabs = w.nodes("tabs")
    val docked = footer.isNotEmpty() || tabs.isNotEmpty()
    // Des onglets qui flottent : la page passe dessous.
    val floating = look.glass && tabs.isNotEmpty() && footer.isEmpty()
    val children = w.nodes()
    val films = children.firstOrNull { it.getString("type") == "reels" }
    // Les vidéos sur tout l'écran : ni titre ni onglets du haut, juste la flèche.
    val bare = films != null && w.on("bare")
    val scroll = remember { Places.state(Places.scrolls, place) { ScrollState(0) } }
    val list = remember { Places.state(Places.lists, place) { LazyListState() } }
    if (w.getBoolean("stick")) {
        // En bas à l'ouverture, puis à chaque nouvel élément et quand le clavier s'ouvre.
        val count = children.size
        val keyboard = WindowInsets.ime.getBottom(LocalDensity.current)
        LaunchedEffect(count, scroll.maxValue, keyboard > 0) { scroll.scrollTo(scroll.maxValue) }
    }
    val bubbles = children.any { it.getString("type") == "bubble" }
    val swipe = rememberSwipe(children.firstOrNull { it.getString("type") == "chips" && it.on("swipe") })
    val enter = remember { Animatable(if (Places.turn != 0) 1f else 0f) }
    LaunchedEffect(Unit) { enter.animateTo(1f, tween(280)) }
    val entering = Modifier.graphicsLayer {
        alpha = enter.value
        translationY = (1f - enter.value) * 12.dp.toPx()
    }
    SystemBars(
        if (bare) Color.Black else if (cover != null) colors.primaryContainer else colors.background,
        if (films != null) Color.Black else if (docked) colors.surface else colors.background,
    )
    BackHandler(enabled = back != null) { leave(back) }
    w.optJSONObject("dialog")?.let { Question(it) }
    Sheet(w) { Node(it) }
    val tale = children.firstOrNull { it.getString("type") == "story" }
    if (tale != null) {
        SystemBars(Color.Black, Color.Black)
        Box(Modifier.fillMaxSize().background(Color.Black)) {
            StoryView(tale, w.has("sheet")) { Node(it) }
            Notice(w.optString("notice"), Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(bottom = 80.dp, start = 16.dp, end = 16.dp))
        }
        return
    }
    children.firstOrNull { it.getString("type") == "call_page" }?.let {
        Box(Modifier.fillMaxSize()) {
            CallPage(it)
            if (back != null) {
                Box(Modifier.statusBarsPadding().padding(16.dp)) { RoundButton(BACK, say("Back", "Retour")) { leave(back) } }
            }
        }
        return
    }
    val round = w.nodes("floating").firstOrNull()
    val scope = rememberCoroutineScope()
    // Toucher l'onglet où l'on est déjà remonte en haut de la page.
    val top: () -> Unit = {
        scope.launch {
            scroll.animateScrollTo(0)
            if (list.firstVisibleItemIndex > 4) list.scrollToItem(4)
            list.animateScrollToItem(0)
        }
    }
    val side = if (look.compact) 16.dp else 20.dp
    val gap = if (bubbles) 7.dp else if (look.compact) 14.dp else 16.dp
    Scaffold(
        containerColor = if (films != null) Color.Black else colors.background,
        contentWindowInsets = WindowInsets(0, 0, 0, 0),
        topBar = {
            Column {
                if (cover == null && !bare) TitleBar(w, back)
                if (w.has("ribbon")) Ribbon(w, if (cover == null && !bare) Modifier else Modifier.statusBarsPadding())
            }
        },
        bottomBar = { if (floating) FloatingTabs(tabs, bare, top) else if (docked) Dock(footer, tabs) },
        floatingActionButton = {
            if (round != null) {
                FloatingActionButton(
                    { Bridge.click(round.id("click")) }, (if (floating) Modifier.offset(y = 6.dp) else Modifier).size(62.dp).semantics { contentDescription = round.getString("label") },
                    shape = CircleShape, containerColor = fill(), contentColor = onFill(),
                ) { Icon(icon(round.getString("icon")), null, Modifier.size(27.dp)) }
            }
        },
    ) { bars ->
        val under = if (floating) bars.calculateBottomPadding() else 0.dp
        val inside = PaddingValues(top = bars.calculateTopPadding(), bottom = bars.calculateBottomPadding() - under)
        val frame = Modifier.padding(inside).consumeWindowInsets(inside).imePadding()
            .then(if (docked) Modifier else Modifier.navigationBarsPadding()).fillMaxSize()
        /** Chaque morceau de la page, avec sa marge. Les rangées qui défilent vont jusqu'au bord. */
        val piece: @Composable (JSONObject) -> Unit = { child ->
            val type = child.getString("type")
            val wide = type == "chips" || type == "banner" || type == "strip" && !child.on("paged") || type == "grid" && child.on("tight")
            val section = type == "text" && child.getString("style") == "heading"
            val still = if (type == "chips" && child.on("swipe")) Modifier else swipe.follow
            val above = if (section) still.padding(top = 8.dp) else still
            CompositionLocalProvider(LocalSide provides if (wide) side else 0.dp) {
                Node(child, if (wide) above else above.padding(horizontal = side), section)
            }
        }
        // Des onglets soulignés restent en haut pendant que la page défile.
        val sticky = { child: JSONObject -> child.getString("type") == "chips" && child.on("lines") }
        val above = if (children.firstOrNull()?.let { it.getString("type") == "banner" || sticky(it) } == true) 0.dp else 10.dp
        val page: @Composable () -> Unit = {
            when {
                // La vidéo passe sous l'heure ; seuls les boutons s'en écartent.
                bare -> Box(frame) {
                    val clear = if (w.has("ribbon")) 0.dp else WindowInsets.statusBars.asPaddingValues().calculateTopPadding()
                    Reels(films!!, place, clear, under, swipe.follow.fillMaxSize()) { Node(it) }
                    if (back != null) {
                        Box(
                            Modifier.padding(start = 12.dp, top = clear + 12.dp).size(44.dp).clip(CircleShape).background(Color.Black.copy(alpha = 0.45f))
                                .clickable { leave(back) }.semantics { contentDescription = say("Back", "Retour") },
                            contentAlignment = Alignment.Center,
                        ) { Icon(icon(BACK), null, Modifier.size(23.dp), tint = Color.White) }
                    }
                }
                films != null -> Column(frame) {
                    children.filter { it !== films }.forEach { Chips(it, if (it.on("lines")) Modifier else Modifier.padding(vertical = 10.dp), night = true) }
                    Reels(films, place, 0.dp, under, swipe.follow.fillMaxWidth().weight(1f)) { Node(it) }
                }
                cover == null && !w.getBoolean("stick") && children.any { heavy(it) || sticky(it) } -> LazyColumn(
                    frame.then(entering), list,
                    contentPadding = PaddingValues(top = above, bottom = 28.dp + under + if (round != null) 50.dp else 0.dp),
                    verticalArrangement = Arrangement.spacedBy(gap),
                ) {
                    children.forEach { child ->
                        if (sticky(child)) stickyHeader { Box(Modifier.background(colors.background)) { piece(child) } } else item { piece(child) }
                    }
                }
                else -> Column(frame.verticalScroll(scroll)) {
                    if (cover != null) Cover(w, cover)
                    val body = Modifier.fillMaxWidth().then(entering)
                    Column(
                        if (cover != null) {
                            body.offset(y = (-30).dp)
                                .background(colors.background, RoundedCornerShape(topStart = 30.dp, topEnd = 30.dp))
                                .padding(top = 28.dp)
                        } else {
                            body.padding(top = above, bottom = 28.dp + under + if (round != null) 50.dp else 0.dp)
                        },
                        verticalArrangement = Arrangement.spacedBy(gap),
                    ) { children.forEach { piece(it) } }
                }
            }
        }
        Box(Modifier.fillMaxSize().then(swipe.gesture())) {
            val refresh = w.id("refresh")
            if (refresh != null && films == null) {
                var turning by remember { mutableStateOf(false) }
                LaunchedEffect(turning) {
                    if (turning) {
                        delay(1100)
                        turning = false
                    }
                }
                PullToRefreshBox(
                    turning,
                    {
                        turning = true
                        Bridge.click(refresh)
                    },
                    Modifier.fillMaxSize(),
                    indicator = {},
                    content = { page() },
                )
                if (turning) CircularProgressIndicator(
                    Modifier.align(Alignment.TopCenter).padding(top = inside.calculateTopPadding() + 14.dp).size(30.dp), strokeWidth = 3.dp,
                )
            } else {
                page()
            }
            Notice(
                w.optString("notice"),
                Modifier.align(if (round != null) Alignment.BottomStart else Alignment.BottomCenter)
                    .padding(bottom = bars.calculateBottomPadding() + 14.dp).imePadding()
                    .padding(start = 16.dp, end = if (round != null) 88.dp else 16.dp),
            )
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

/** Une barre fine qui reste sous le titre, comme un appel en cours. */
@Composable
private fun Ribbon(w: JSONObject, modifier: Modifier) {
    Row(
        Modifier.fillMaxWidth().background(fill()).clickable { Bridge.click(w.id("ribbon_click")) }.then(modifier)
            .heightIn(min = 44.dp).padding(horizontal = 20.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon(w.getString("ribbon_icon")), null, Modifier.size(18.dp), tint = onFill())
        Text(w.getString("ribbon"), color = onFill(), fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun TitleBar(w: JSONObject, back: Int?) {
    val action = w.optJSONObject("action")
    val subtitle = w.getString("subtitle")
    val look = LocalLook.current
    val header = w.nodes("header")
    if (header.isNotEmpty() || look.glass) {
        val colors = MaterialTheme.colorScheme
        Column(Modifier.fillMaxWidth().background(colors.surface)) {
            Row(
                Modifier.statusBarsPadding().fillMaxWidth().heightIn(min = 62.dp).padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                CompositionLocalProvider(LocalContentColor provides colors.onSurface) {
                    if (header.isNotEmpty()) {
                        if (back != null) RoundButton(BACK, say("Back", "Retour")) { leave(back) }
                        header.forEach {
                            if (it.getString("type") == "text") {
                                Text(it.getString("value"), Modifier.weight(1f), fontSize = 21.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                            } else {
                                Node(it, if (it.fixed()) Modifier else Modifier.weight(1f), gap = 1.dp)
                            }
                        }
                    } else {
                        if (back != null) RoundButton(BACK, say("Back", "Retour")) { leave(back) }
                        Column(Modifier.weight(1f)) {
                            Text(w.getString("title"), style = style("title"), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            if (subtitle.isNotEmpty()) Text(subtitle, style = style("caption"), color = colors.onSurfaceVariant, maxLines = 1)
                        }
                        if (action != null) RoundButton(action.getString("icon"), action.getString("label")) { Bridge.click(action.id("click")) }
                    }
                }
            }
            HorizontalDivider(color = colors.outlineVariant)
        }
        return
    }
    Row(
        Modifier.statusBarsPadding().fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (back != null) RoundButton(BACK, say("Back", "Retour")) { leave(back) }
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
                ) {
                    // Comptés depuis le bas : une ligne qui arrive au-dessus du champ ne ferme pas le clavier.
                    footer.forEachIndexed { i, w -> key(footer.size - i) { Node(w) } }
                }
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
                                        Badge(
                                            containerColor = fill(),
                                            contentColor = onFill(),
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

@OptIn(ExperimentalFoundationApi::class, ExperimentalLayoutApi::class)
@Composable
private fun Node(w: JSONObject, place: Modifier = Modifier, section: Boolean = false, gap: Dp? = null) {
    val modifier = place.then(entering(w))
    val colors = MaterialTheme.colorScheme
    val radius = LocalRadius.current
    val large = RoundedCornerShape(radius.dp)
    val medium = RoundedCornerShape((radius * 0.8f).dp)
    val inScreen = LocalInScreen.current
    val look = LocalLook.current
    when (w.getString("type")) {
        "column" -> Column(
            modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(gap ?: if (inScreen) 16.dp else 20.dp),
            horizontalAlignment = if (inScreen) Alignment.Start else Alignment.CenterHorizontally,
        ) {
            // Sous une photo ronde, dans une carte, le nom reprend sa taille.
            val heading = LocalHeading.current
            CompositionLocalProvider(LocalHeading provides if (heading == 135) 0 else heading) { w.nodes().forEach { Node(it) } }
        }

        "row" -> {
            val top = w.on("top")
            Row(
                modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(if (look.compact) 10.dp else 12.dp),
                verticalAlignment = if (top) Alignment.Top else Alignment.CenterVertically,
            ) {
                CompositionLocalProvider(LocalHeading provides if (top) 150 else LocalHeading.current) {
                    w.nodes().forEach { Node(it, if (it.fixed()) Modifier else Modifier.weight(1f), gap = gap ?: 2.dp) }
                }
            }
        }

        "wrap" -> FlowRow(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            w.nodes().forEach { Node(it, Modifier.align(Alignment.CenterVertically)) }
        }

        "banner" -> Banner(w, modifier)

        "people" -> People(w, modifier)

        "calendar" -> MonthBox(w, modifier)

        "curve" -> Curve(w, modifier)

        "strip" -> Strip(w, modifier) { child, place -> Node(child, place, gap = 6.dp) }

        "search_bar" -> SearchBar(w, modifier)

        "reels" -> Unit

        "list" -> Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            w.nodes().forEach { Node(it) }
        }

        "grid" -> {
            val columns = w.optInt("columns", 2)
            val space = if (w.on("tight")) 2.dp else 14.dp
            CompositionLocalProvider(LocalTight provides w.on("tight")) {
                Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(space)) {
                    w.nodes().chunked(columns).forEach { line ->
                        // Des cartes de texte côte à côte ont la même hauteur.
                        val even = line.all { c -> c.getString("type") == "card" && c.nodes().all { it.getString("type") == "text" } }
                        Row(if (even) Modifier.height(IntrinsicSize.Max) else Modifier, horizontalArrangement = Arrangement.spacedBy(space)) {
                            line.forEach { Node(it, if (even) Modifier.weight(1f).fillMaxHeight() else Modifier.weight(1f)) }
                            repeat(columns - line.size) { Spacer(Modifier.weight(1f)) }
                        }
                    }
                }
            }
        }

        "loading" -> Waiting(w, modifier)

        "divider" -> HorizontalDivider(modifier, color = colors.outlineVariant)

        "text" -> {
            val name = w.getString("style")
            val color = when (name) {
                "error" -> colors.error
                "caption" -> LocalContentColor.current.copy(alpha = 0.74f)
                else -> LocalContentColor.current
            }
            Words(w, modifier, style(if (section) "section" else name), color)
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

        "tag" -> {
            val tint = if (w.has("tint")) hex(w.getString("tint")) else null
            val shape = modifier.clip(CircleShape)
            val fill = if (tint == null) shape.background(colors.primary.copy(alpha = 0.13f)) else {
                shape.background(tint.copy(alpha = 0.1f)).border(1.dp, tint.copy(alpha = 0.4f), CircleShape)
            }
            val click = w.id("click")
            val box = if (click == null) fill else fill.clickable { Bridge.click(click) }
            Row(
                box.padding(horizontal = 11.dp, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(5.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val ink = tint ?: LocalContentColor.current
                val mark = w.optString("icon")
                if (mark.isNotEmpty()) Icon(icon(mark), null, Modifier.size(14.dp), tint = ink)
                Text(
                    w.getString("label"), color = ink, style = style("small").copy(fontSize = if (tint == null) 13.sp else 12.sp), maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        "icon_button" -> IconButtonBox(w, modifier)

        "bubble" -> {
            val mine = w.getBoolean("mine")
            val at = w.getLong("at")
            val sender = w.optString("sender")
            val inGroup = w.has("sender")
            Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.Bottom) {
            if (inGroup) {
                // La photo se montre à côté du dernier message d'affilée.
                if (w.on("sender_last")) Face(w.optString("sender_photo"), sender, 28.dp) else Spacer(Modifier.width(28.dp))
            }
            Box(Modifier.weight(1f), contentAlignment = if (mine) Alignment.CenterEnd else Alignment.CenterStart) {
                val long = w.id("long")
                val shape = RoundedCornerShape(18.dp, 18.dp, if (mine) 5.dp else 18.dp, if (mine) 18.dp else 5.dp)
                val press = if (long == null) Modifier else Modifier.clip(shape).combinedClickable(onLongClick = { Bridge.click(long) }) {}
                Surface(
                    Modifier.fillMaxWidth(0.82f).wrapContentWidth(if (mine) Alignment.End else Alignment.Start).then(press),
                    shape = shape,
                    color = if (mine) fill() else colors.surface,
                    contentColor = if (mine) onFill() else colors.onSurface,
                    border = if (w.on("highlight")) BorderStroke(2.dp, if (mine) colors.onSurface else colors.primary) else null,
                ) {
                    Column(Modifier.padding(start = 13.dp, end = 13.dp, top = 9.dp, bottom = 7.dp), horizontalAlignment = Alignment.End) {
                        val inside = w.nodes()
                        if (sender.isNotEmpty() && !w.on("sender_hidden")) {
                            Text(sender, Modifier.align(Alignment.Start), color = colors.primary, fontSize = 12.sp, lineHeight = 17.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                        }
                        val quote = w.optString("quote")
                        if (quote.isNotEmpty()) {
                            val ink = LocalContentColor.current
                            Row(
                                Modifier.align(Alignment.Start).padding(bottom = 5.dp).height(IntrinsicSize.Min).clip(RoundedCornerShape(9.dp))
                                    .background(ink.copy(alpha = 0.1f)),
                            ) {
                                Box(Modifier.width(3.dp).fillMaxHeight().background(if (mine) ink else colors.primary))
                                Column(Modifier.padding(horizontal = 9.dp, vertical = 5.dp)) {
                                    Text(w.optString("quote_name"), color = if (mine) ink else colors.primary, fontSize = 11.5.sp, lineHeight = 15.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                                    Text(quote, fontSize = 12.5.sp, lineHeight = 17.sp, maxLines = 2, overflow = TextOverflow.Ellipsis, color = ink.copy(alpha = 0.8f))
                                }
                            }
                        }
                        if (inside.isNotEmpty()) {
                            Column(Modifier.width(250.dp).padding(bottom = 4.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                inside.forEach { Node(it) }
                            }
                        }
                        if (w.getString("text").isNotEmpty()) {
                            Text(
                                w.getString("text"), Modifier.align(Alignment.Start), fontStyle = if (w.on("faded")) FontStyle.Italic else null,
                                color = LocalContentColor.current.copy(alpha = if (w.on("faded")) 0.65f else 1f),
                            )
                        }
                        if (at > 0) {
                            val status = w.getInt("status")
                            // Coches lues : bleu clair sur une bulle foncée, bleu vif sur une bulle claire.
                            val read = hex(if (onFill().luminance() > 0.5f) "#8fdcff" else "#0b45d8")
                            val ticks = buildAnnotatedString {
                                if (w.has("note")) append(w.optString("note") + " · ")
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
        }

        "time" -> Text(
            clock(w.getLong("at")), modifier,
            style = style("caption").copy(fontSize = 13.sp), color = LocalContentColor.current.copy(alpha = 0.7f),
        )

        "avatar" -> Box(
            modifier.size(if (w.on("small")) 40.dp else 64.dp).background(colors.primary, CircleShape).clearAndSetSemantics { },
            contentAlignment = Alignment.Center,
        ) { Text(w.getString("label"), color = colors.onPrimary, style = style("title").copy(fontSize = if (w.on("small")) 15.sp else 23.sp)) }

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
                val stamp = w.optString("stamp")
                if (stamp.isNotEmpty()) {
                    val side = (if (size > 0) size else w.getInt("height")) * 0.2f
                    Box(Modifier.size((side + 8).dp).background(Color.White, RoundedCornerShape(12.dp)), contentAlignment = Alignment.Center) {
                        Photo(stamp, true, Modifier.size(side.dp))
                    }
                }
            }
        }

        "photo" -> PhotoBox(w, modifier, (if (LocalTight.current) 0f else if (look.outline) radius.toFloat() else radius * 0.72f).dp)

        "audio" -> AudioView(w, modifier)
        "video" -> if (w.on("quiet")) {
            QuietVideo(w, modifier, (if (LocalTight.current) 0f else if (look.outline) radius.toFloat() else radius * 0.72f).dp)
        } else {
            VideoBox(w, modifier.clip(RoundedCornerShape((radius * 0.72f).dp)))
        }
        "pin_map" -> PinMap(w, modifier.clip(RoundedCornerShape((radius * 0.72f).dp)))
        "map" -> MapBox(w, modifier.clip(RoundedCornerShape((radius * 0.72f).dp)))

        "button" -> {
            val click = w.id("click")
            val size = modifier.fillMaxWidth().heightIn(min = 54.dp)
            if (w.on("small") || w.on("plain") || w.on("solid")) {
                return SmallButton(w, modifier, if (look.pill) CircleShape else medium)
            }
            val shape = if (look.pill) CircleShape else medium
            val label: @Composable RowScope.() -> Unit = {
                val mark = w.optString("icon")
                if (mark.isNotEmpty()) Icon(icon(mark), null, Modifier.padding(end = 8.dp).size(18.dp))
                Text(w.getString("label"), style = style("button"), textAlign = TextAlign.Center)
            }
            val padding = PaddingValues(horizontal = 14.dp, vertical = 10.dp)
            if (w.getBoolean("primary")) {
                Button(
                    { Bridge.click(click) }, size, enabled = click != null, shape = shape, contentPadding = padding,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = fill(),
                        contentColor = onFill(),
                        disabledContainerColor = fill().copy(alpha = 0.4f),
                        disabledContentColor = onFill().copy(alpha = 0.8f),
                    ),
                    content = label,
                )
            } else {
                val ink = LocalContentColor.current
                OutlinedButton(
                    { Bridge.click(click) }, size, enabled = click != null, shape = shape, contentPadding = padding,
                    border = BorderStroke(1.5.dp, ink.copy(alpha = if (click != null) 0.3f else 0.15f)),
                    colors = ButtonDefaults.outlinedButtonColors(
                        contentColor = ink, disabledContentColor = ink.copy(alpha = 0.45f),
                    ),
                    content = label,
                )
            }
        }

        "chips" -> Chips(w, modifier)

        "stepper" -> Row(
            modifier.background(colors.onSurface.copy(alpha = 0.07f), CircleShape),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val less = w.id("less")
            val more = w.id("more")
            IconButton({ Bridge.click(less) }, Modifier.size(44.dp), enabled = less != null) {
                Icon(icon(LESS), say("Less", "Moins"), Modifier.size(20.dp))
            }
            Text(w.getString("value"), Modifier.widthIn(min = 22.dp), textAlign = TextAlign.Center, style = style("button"))
            IconButton({ Bridge.click(more) }, Modifier.size(44.dp), enabled = more != null) {
                Icon(icon(MORE), say("More", "Plus"), Modifier.size(20.dp))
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
            val framed = look.outline && !LocalInSheet.current
            Surface(
                { Bridge.click(click) }, modifier.fillMaxWidth(), enabled = click != null, shape = medium, color = colors.surface,
                border = if (framed) BorderStroke(1.dp, colors.outlineVariant) else null,
            ) {
                Row(
                    Modifier.heightIn(min = 60.dp).padding(horizontal = if (framed) 14.dp else 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (framed) {
                        Box(Modifier.size(38.dp).background(tinted(), CircleShape), contentAlignment = Alignment.Center) {
                            Icon(icon(w.getString("icon")), null, Modifier.size(19.dp), tint = colors.primary)
                        }
                    } else {
                        Icon(icon(w.getString("icon")), null, Modifier.size(23.dp))
                    }
                    Text(w.getString("label"), Modifier.weight(1f), style = style("label"))
                    Text(w.getString("detail"), color = colors.onSurfaceVariant)
                    Icon(icon(NEXT), null, tint = colors.onSurfaceVariant)
                }
            }
        }

        "switch" -> {
            val toggle = w.id("toggle")
            val checked = w.getBoolean("checked")
            Surface(modifier.fillMaxWidth(), shape = medium, color = colors.surface, border = if (look.outline) BorderStroke(1.dp, colors.outlineVariant) else null) {
                Row(
                    Modifier.toggleable(checked, enabled = toggle != null, role = Role.Switch) { Bridge.click(toggle) }
                        .heightIn(min = 60.dp).padding(horizontal = 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(w.getString("label"), Modifier.weight(1f), style = style("label"))
                    Switch(
                        checked, null, enabled = toggle != null,
                        colors = SwitchDefaults.colors(
                            checkedTrackColor = fill(),
                            checkedThumbColor = onFill(),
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
            val children = w.nodes()
            val flat = w.on("flat")
            val flush = w.on("flush")
            // Une carte qui commence par une image n'a pas de cadre : l'image suffit.
            val poster = look.outline && !primary && !flush && children.firstOrNull().let { it?.getString("type") in listOf("photo", "video") && it?.on("round") != true }
            val bare = flat || poster
            val chosen = w.on("chosen")
            val color = if (bare) Color.Transparent else if (chosen) tinted(0.1f) else if (primary) colors.primaryContainer else colors.surface
            val ink = if (primary) colors.onPrimaryContainer else if (bare) LocalContentColor.current else colors.onSurface
            val border = if (chosen) BorderStroke(1.dp, colors.primary) else if (look.outline && !bare && !primary) BorderStroke(1.dp, colors.outlineVariant) else null
            val shadow = if (primary || bare || look.outline) 0.dp else 1.dp
            val shape = if (bare) RoundedCornerShape(0.dp) else large
            val heading = if (flat || flush) 160 else if (primary) 0 else 135
            val body: @Composable () -> Unit = {
                Column(
                    Modifier.padding(if (bare) 0.dp else if (flush) 0.dp else if (primary) 20.dp else 12.dp),
                    verticalArrangement = Arrangement.spacedBy(if (flat) 9.dp else if (poster) 3.dp else 6.dp),
                ) {
                    CompositionLocalProvider(LocalHeading provides heading) {
                        children.forEach {
                            val edge = it.getString("type") in listOf("photo", "video", "strip")
                            Node(
                                it, if (flush && !edge) Modifier.padding(horizontal = 14.dp, vertical = 6.dp) else Modifier,
                                gap = if (primary) 10.dp else null,
                            )
                        }
                    }
                }
            }
            if (click != null) {
                Surface({ Bridge.click(click) }, modifier.fillMaxWidth(), shape = shape, color = color, contentColor = ink, shadowElevation = shadow, border = border, content = body)
            } else {
                Surface(modifier.fillMaxWidth(), shape = shape, color = color, contentColor = ink, shadowElevation = shadow, border = border, content = body)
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
    // Une ligne ajoutée au-dessus décale les champs : sans la clé, l'e-mail prendrait les points du mot de passe.
    var hidden by remember(password) { mutableStateOf(password) }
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
                    Text(if (hidden) say("Show", "Afficher") else say("Hide", "Masquer"), style = style("small"), color = colors.onSurface)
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
