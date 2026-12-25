package rust.ui

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.ShoppingCart
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        Bridge.start(applicationContext)
        setContent {
            val state = Bridge.state
            RustTheme(state.getJSONObject("theme")) { radius ->
                Root(state.getJSONObject("root"), radius)
            }
        }
    }
}

/** L'identifiant d'une action, ou null si Rust n'en a pas donné. */
private fun JSONObject.id(name: String): Int? = if (isNull(name)) null else getInt(name)

private fun JSONObject.color(name: String) =
    Color(android.graphics.Color.parseColor(getString(name)))

private fun JSONObject.children(name: String = "children"): List<JSONObject> {
    val array = getJSONArray(name)
    return List(array.length()) { array.getJSONObject(it) }
}

@Composable
private fun RustTheme(theme: JSONObject, content: @Composable (radius: Int) -> Unit) {
    val dark = isSystemInDarkTheme()
    val c = theme.getJSONObject(if (dark) "dark" else "light")
    val text = c.color("text")
    val colors = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = c.color("accent"),
        onPrimary = c.color("on_accent"),
        background = c.color("background"),
        onBackground = text,
        surface = c.color("surface"),
        onSurface = text,
        onSurfaceVariant = text,
        outline = text,
    )
    val font = when (theme.getString("font")) {
        "serif" -> FontFamily.Serif
        "mono" -> FontFamily.Monospace
        else -> FontFamily.SansSerif
    }
    val base = Typography()
    val type = base.copy(
        displayLarge = base.displayLarge.copy(fontFamily = font, fontSize = 140.sp, lineHeight = 150.sp, fontWeight = FontWeight.Bold),
        headlineLarge = base.headlineLarge.copy(fontFamily = font, fontWeight = FontWeight.SemiBold),
        titleLarge = base.titleLarge.copy(fontFamily = font, fontSize = 28.sp, lineHeight = 34.sp, fontWeight = FontWeight.Bold),
        bodyLarge = base.bodyLarge.copy(fontFamily = font, fontSize = 18.sp, lineHeight = 26.sp),
        titleMedium = base.titleMedium.copy(fontFamily = font, fontSize = 18.sp, lineHeight = 24.sp, fontWeight = FontWeight.SemiBold),
        bodyMedium = base.bodyMedium.copy(fontFamily = font, fontSize = 15.sp),
        labelMedium = base.labelMedium.copy(fontFamily = font),
        bodySmall = base.bodySmall.copy(fontFamily = font),
        labelLarge = base.labelLarge.copy(fontFamily = font, fontSize = 17.sp, lineHeight = 22.sp),
    )
    MaterialTheme(colorScheme = colors, typography = type) { content(theme.getInt("radius")) }
}

@Composable
private fun Root(w: JSONObject, radius: Int) {
    if (w.getString("type") == "screen") {
        // Un nouvel écran repart du haut.
        key(w.getString("title")) { Screen(w, radius) }
        return
    }
    Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Box(Modifier.safeDrawingPadding().padding(20.dp), contentAlignment = Alignment.Center) {
            Column(Modifier.widthIn(max = 400.dp).verticalScroll(rememberScrollState())) {
                Node(w, radius)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Screen(w: JSONObject, radius: Int) {
    val back = w.id("back")
    val colors = MaterialTheme.colorScheme
    BackHandler(enabled = back != null) { Bridge.click(back) }
    Scaffold(
        containerColor = colors.background,
        topBar = {
            TopAppBar(
                title = { Text(w.getString("title")) },
                navigationIcon = {
                    if (back != null) {
                        IconButton(onClick = { Bridge.click(back) }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Retour")
                        }
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = colors.background,
                    titleContentColor = colors.onBackground,
                    navigationIconContentColor = colors.onBackground,
                ),
            )
        },
        bottomBar = { Tabs(w.children("tabs")) },
    ) { bars ->
        Column(
            Modifier.padding(bars).consumeWindowInsets(bars).imePadding().verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            w.children().forEach { Node(it, radius) }
        }
    }
}

@Composable
private fun Tabs(tabs: List<JSONObject>) {
    if (tabs.isEmpty()) return
    val colors = MaterialTheme.colorScheme
    NavigationBar(containerColor = colors.surface) {
        tabs.forEach { t ->
            NavigationBarItem(
                selected = t.getBoolean("selected"),
                onClick = { Bridge.click(t.id("click")) },
                label = { Text(t.getString("label")) },
                icon = {
                    val badge = t.getInt("badge")
                    BadgedBox({
                        if (badge > 0) {
                            val selected = t.getBoolean("selected")
                            Badge(
                                containerColor = if (selected) colors.onPrimary else colors.primary,
                                contentColor = if (selected) colors.primary else colors.onPrimary,
                            ) { Text("$badge") }
                        }
                    }) {
                        Icon(
                            when (t.getString("icon")) {
                                "search" -> Icons.Filled.Search
                                "cart" -> Icons.Filled.ShoppingCart
                                "person" -> Icons.Filled.Person
                                "settings" -> Icons.Filled.Settings
                                "favorite" -> Icons.Filled.Favorite
                                else -> Icons.Filled.Home
                            },
                            contentDescription = null,
                        )
                    }
                },
                colors = NavigationBarItemDefaults.colors(
                    indicatorColor = colors.primary,
                    selectedIconColor = colors.onPrimary,
                    selectedTextColor = colors.onSurface,
                    unselectedIconColor = colors.onSurface,
                    unselectedTextColor = colors.onSurface,
                ),
            )
        }
    }
}

@Composable
private fun Node(w: JSONObject, radius: Int, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(radius.dp)
    val soft = RoundedCornerShape((radius * 0.6f).dp)
    when (w.getString("type")) {
        "column" -> Column(
            modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) { w.children().forEach { Node(it, radius) } }

        "row" -> Row(
            modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) { w.children().forEach { Node(it, radius, Modifier.weight(1f)) } }

        "list" -> Column(
            modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) { w.children().forEach { Node(it, radius) } }

        "text" -> Text(
            w.getString("value"),
            if (w.getBoolean("center")) modifier.fillMaxWidth() else modifier,
            color = if (w.getString("style") == "error") colors.error else LocalContentColor.current,
            textAlign = if (w.getBoolean("center")) TextAlign.Center else null,
            style = when (w.getString("style")) {
                "heading" -> MaterialTheme.typography.titleMedium
                "caption" -> MaterialTheme.typography.bodyMedium
                "display" -> MaterialTheme.typography.displayLarge
                "title" -> MaterialTheme.typography.headlineLarge
                else -> MaterialTheme.typography.bodyLarge
            },
        )

        "button" -> {
            val click = w.id("click")
            val size = modifier.fillMaxWidth().heightIn(min = 56.dp)
            if (w.getBoolean("primary")) {
                Button({ Bridge.click(click) }, size, enabled = click != null, shape = shape) {
                    Text(w.getString("label"))
                }
            } else {
                OutlinedButton(
                    { Bridge.click(click) }, size, enabled = click != null, shape = shape,
                    border = BorderStroke(2.dp, colors.onBackground.copy(alpha = if (click != null) 1f else 0.4f)),
                    colors = androidx.compose.material3.ButtonDefaults.outlinedButtonColors(
                        contentColor = colors.onBackground,
                    ),
                ) { Text(w.getString("label")) }
            }
        }

        "text_field" -> {
            val multiline = w.getBoolean("multiline")
            val password = w.getBoolean("password")
            val submit = w.id("submit")
            Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(w.getString("label"), color = colors.onBackground, style = MaterialTheme.typography.labelLarge)
                OutlinedTextField(
                    value = w.getString("value"),
                    onValueChange = { Bridge.input(w.id("input"), it) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = !multiline,
                    minLines = if (multiline) 4 else 1,
                    shape = soft,
                    keyboardOptions = KeyboardOptions(
                        capitalization = if (password) KeyboardCapitalization.None else KeyboardCapitalization.Sentences,
                        keyboardType = if (password) KeyboardType.Password else KeyboardType.Text,
                        imeAction = if (submit != null) ImeAction.Done else ImeAction.Default,
                    ),
                    visualTransformation = if (password) PasswordVisualTransformation() else VisualTransformation.None,
                    keyboardActions = KeyboardActions(onDone = { Bridge.click(submit) }),
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedContainerColor = colors.surface,
                        unfocusedContainerColor = colors.surface,
                    ),
                )
            }
        }

        "grid" -> Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            w.children().chunked(2).forEach { pair ->
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    pair.forEach { Node(it, radius, Modifier.weight(1f)) }
                    if (pair.size == 1) Box(Modifier.weight(1f))
                }
            }
        }

        "card" -> {
            val click = w.id("click")
            val primary = w.getBoolean("primary")
            val body: @Composable () -> Unit = {
                Column(Modifier.padding(if (primary) 20.dp else 14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    w.children().forEach { Node(it, radius) }
                }
            }
            val color = if (primary) colors.primary else colors.surface
            if (click != null) {
                Surface({ Bridge.click(click) }, modifier.fillMaxWidth(), shape = shape, color = color, content = body)
            } else {
                Surface(modifier.fillMaxWidth(), shape = shape, color = color, content = body)
            }
        }

        "tile" -> Box(
            modifier.fillMaxWidth().height(110.dp).clip(RoundedCornerShape((radius * 0.7f).dp))
                .background(w.color("color")).clearAndSetSemantics { },
            contentAlignment = Alignment.Center,
        ) { Text(w.getString("emoji"), fontSize = 56.sp, lineHeight = 64.sp) }

        "switch" -> {
            val toggle = w.id("toggle")
            Surface(modifier.fillMaxWidth(), shape = soft, color = colors.surface) {
                Row(
                    Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(w.getString("label"), Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                    Switch(w.getBoolean("checked"), { Bridge.click(toggle) }, enabled = toggle != null)
                }
            }
        }

        "item" -> {
            val toggle = w.id("toggle")
            val click = w.id("click")
            Surface(modifier.fillMaxWidth(), shape = soft, color = colors.surface) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(
                        checked = w.getBoolean("checked"),
                        onCheckedChange = { Bridge.click(toggle) },
                        enabled = toggle != null,
                    )
                    Text(
                        w.getString("title"),
                        Modifier.weight(1f).clickable(enabled = click != null) { Bridge.click(click) }
                            .padding(vertical = 16.dp, horizontal = 4.dp),
                        color = colors.onSurface,
                        style = MaterialTheme.typography.bodyLarge,
                    )
                }
            }
        }
    }
}
