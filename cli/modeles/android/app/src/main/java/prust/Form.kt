package prust

import android.text.format.DateFormat
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.roundToInt
import org.json.JSONObject

private const val OPEN = "M7 10l5 5 5-5z"
private const val CALENDAR =
    "M19 4h-1V2h-2v2H8V2H6v2H5c-1.11 0-1.99.9-1.99 2L3 20c0 1.1.89 2 2 2h14c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2zm0 16H5V9h14v11z"
private const val CLOCK =
    "M11.99 2C6.47 2 2 6.48 2 12s4.47 10 9.99 10C17.52 22 22 17.52 22 12S17.52 2 11.99 2zM12 20c-4.42 0-8-3.58-8-8s3.58-8 8-8 8 3.58 8 8-3.58 8-8 8zm.5-13H11v6l5.25 3.15.75-1.23-4.5-2.67z"

/** L'arrivée d'un composant à l'écran. */
@Composable
fun entering(w: JSONObject): Modifier {
    val name = w.optString("enter")
    if (name.isEmpty()) return Modifier
    val shown = remember(w.getString("type"), name) { Animatable(0f) }
    LaunchedEffect(shown) { shown.animateTo(1f, tween(300)) }
    return Modifier.graphicsLayer {
        alpha = shown.value
        if (name == "rise") translationY = (1f - shown.value) * 14.dp.toPx()
        if (name == "zoom") {
            scaleX = 0.92f + 0.08f * shown.value
            scaleY = scaleX
        }
    }
}

@Composable
fun CheckLine(w: JSONObject, modifier: Modifier, shape: Shape) {
    val colors = MaterialTheme.colorScheme
    val toggle = w.id("toggle")
    val checked = w.getBoolean("checked")
    Surface(modifier.fillMaxWidth(), shape = shape, color = colors.surface) {
        Row(
            Modifier.toggleable(checked, enabled = toggle != null, role = Role.Checkbox) { Bridge.click(toggle) }
                .heightIn(min = 60.dp).padding(horizontal = 14.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Checkbox(checked, null, colors = CheckboxDefaults.colors(uncheckedColor = colors.onSurfaceVariant))
            Text(w.getString("label"), Modifier.weight(1f).padding(vertical = 10.dp), style = style("label"))
        }
    }
}

@Composable
fun SliderBox(w: JSONObject, modifier: Modifier, shape: Shape) {
    val colors = MaterialTheme.colorScheme
    val change = w.id("change")
    val value = w.getDouble("value")
    val min = w.getDouble("min")
    val max = w.getDouble("max")
    val step = w.getDouble("step")
    val label = w.getString("label")
    val detail = w.getString("detail")
    Surface(modifier.fillMaxWidth(), shape = shape, color = colors.surface) {
        Column(Modifier.padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 4.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Text(label, Modifier.weight(1f), style = style("label"))
                Text(detail, style = style("button"))
            }
            Slider(
                value = value.toFloat(),
                onValueChange = { raw ->
                    // La valeur la plus proche permise par le pas.
                    val next = (min + ((raw - min) / step).roundToInt() * step).coerceIn(min, max)
                    if (next != value) Bridge.input(change, next.toString())
                },
                modifier = Modifier.holds().semantics {
                    contentDescription = label
                    stateDescription = detail
                },
                enabled = change != null,
                valueRange = min.toFloat()..max.toFloat(),
                colors = SliderDefaults.colors(inactiveTrackColor = colors.onSurface.copy(alpha = 0.14f)),
            )
        }
    }
}

/** Un champ qui ouvre un choix, dessiné comme les champs de saisie. */
@Composable
private fun PickerField(
    label: String, value: String, placeholder: String, path: String, enabled: Boolean, modifier: Modifier, shape: Shape,
    onOpen: () -> Unit, menu: @Composable () -> Unit = {},
) {
    val colors = MaterialTheme.colorScheme
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(7.dp)) {
        // Le champ porte déjà ce nom pour les lecteurs d'écran.
        if (label.isNotEmpty()) Text(label, Modifier.clearAndSetSemantics {}, style = style("small"))
        Box {
            Surface(
                onOpen,
                Modifier.fillMaxWidth().semantics { if (label.isNotEmpty()) contentDescription = label },
                enabled = enabled, shape = shape, color = colors.surface, border = BorderStroke(1.dp, colors.outline),
            ) {
                Row(
                    Modifier.heightIn(min = 56.dp).padding(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        value.ifEmpty { placeholder }, Modifier.weight(1f).padding(vertical = 10.dp),
                        color = if (value.isEmpty()) colors.onSurfaceVariant else colors.onSurface,
                        style = style("body").copy(fontSize = 17.sp),
                    )
                    Icon(icon(path), null, Modifier.size(22.dp), tint = colors.onSurfaceVariant)
                }
            }
            menu()
        }
    }
}

@Composable
fun SelectField(w: JSONObject, modifier: Modifier, shape: Shape) {
    val colors = MaterialTheme.colorScheme
    val select = w.id("select")
    val options = w.getJSONArray("options")
    val selected = w.id("selected")
    var open by remember { mutableStateOf(false) }
    PickerField(
        w.getString("label"), w.getString("value"), hint(w.getString("placeholder")), OPEN, select != null, modifier, shape,
        { open = true },
    ) {
        DropdownMenu(open, { open = false }, shape = shape, containerColor = colors.surface) {
            for (i in 0 until options.length()) {
                DropdownMenuItem(
                    text = {
                        Text(
                            options.getString(i), style = style(if (i == selected) "button" else "body"),
                            color = if (i == selected) colors.primary else colors.onSurface,
                        )
                    },
                    onClick = {
                        open = false
                        Bridge.input(select, i.toString())
                    },
                )
            }
        }
    }
}

private fun date(text: String): LocalDate? = runCatching { LocalDate.parse(text) }.getOrNull()

private fun time(text: String): LocalTime? = runCatching { LocalTime.parse(text) }.getOrNull()

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DateField(w: JSONObject, modifier: Modifier, shape: Shape) {
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    val clock = w.getBoolean("clock")
    val input = w.id("input")
    val value = w.getString("value")
    val full = DateFormat.is24HourFormat(context)
    var open by remember { mutableStateOf(false) }
    val shown = if (clock) {
        time(value)?.format(DateTimeFormatter.ofPattern(if (full) "HH:mm" else "h:mm a"))
    } else {
        date(value)?.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM))
    }
    PickerField(
        w.getString("label"), shown ?: value, hint(w.getString("placeholder")), if (clock) CLOCK else CALENDAR, input != null,
        modifier, shape, { open = true },
    )
    if (!open) return
    val close = { open = false }
    val cancel: @Composable () -> Unit = {
        TextButton(close) { Text(context.getString(android.R.string.cancel), style = style("button"), color = colors.onSurface) }
    }
    val confirm: @Composable (() -> String?) -> Unit = { read ->
        TextButton({
            read()?.let { Bridge.input(input, it) }
            close()
        }) { Text(context.getString(android.R.string.ok), style = style("button")) }
    }
    if (clock) {
        val start = time(value) ?: LocalTime.now()
        val state = rememberTimePickerState(start.hour, start.minute, full)
        AlertDialog(
            onDismissRequest = close,
            containerColor = colors.surface,
            text = {
                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    TimePicker(
                        state,
                        colors = TimePickerDefaults.colors(
                            clockDialColor = colors.onSurface.copy(alpha = 0.07f),
                            timeSelectorUnselectedContainerColor = colors.onSurface.copy(alpha = 0.07f),
                            timeSelectorSelectedContainerColor = colors.primary,
                            timeSelectorSelectedContentColor = colors.onPrimary,
                            periodSelectorSelectedContainerColor = colors.primary,
                            periodSelectorSelectedContentColor = colors.onPrimary,
                        ),
                    )
                }
            },
            confirmButton = { confirm { LocalTime.of(state.hour, state.minute).toString() } },
            dismissButton = cancel,
        )
    } else {
        val state = rememberDatePickerState(
            (date(value) ?: LocalDate.now()).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli(),
        )
        val dates = DatePickerDefaults.colors(containerColor = colors.surface)
        DatePickerDialog(
            onDismissRequest = close,
            confirmButton = {
                confirm { state.selectedDateMillis?.let { Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString() } }
            },
            dismissButton = cancel,
            colors = dates,
        ) { DatePicker(state, colors = dates) }
    }
}

@Composable
fun ProgressBar(w: JSONObject, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val done by animateFloatAsState(w.getDouble("value").toFloat(), tween(350), label = "avancement")
    Box(
        modifier.fillMaxWidth().height(8.dp).clip(CircleShape).background(colors.onSurface.copy(alpha = 0.12f))
            .semantics { stateDescription = "${(w.getDouble("value") * 100).roundToInt()} %" },
    ) { Box(Modifier.fillMaxHeight().fillMaxWidth(done).background(colors.primary, CircleShape)) }
}

@Composable
fun Reveal(w: JSONObject, modifier: Modifier, content: @Composable () -> Unit) {
    AnimatedVisibility(
        w.getBoolean("visible"), modifier.fillMaxWidth(),
        enter = expandVertically(tween(260)) + fadeIn(tween(260)),
        exit = shrinkVertically(tween(260)) + fadeOut(tween(200)),
    ) { Column(verticalArrangement = Arrangement.spacedBy(16.dp)) { content() } }
}
