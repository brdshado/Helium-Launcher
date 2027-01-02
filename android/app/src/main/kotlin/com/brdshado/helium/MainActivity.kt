package com.brdshado.helium

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.DisposableEffect
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.compose.ui.platform.LocalLifecycleOwner
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private val ObsidianBg = Color(0xFF070B13)
private val ObsidianCard = Color(0xFF101624)
private val ObsidianBorder = Color(0x4438BDF8)
private val HeliumCyan = Color(0xFF38BDF8)
private val HeliumOnCyan = Color(0xFF051320)
private val HeliumAmber = Color(0xFFF59E0B)
private val HeliumGreen = Color(0xFF34D399)
private val HeliumMuted = Color(0xFF94A3B8)
private val HeliumInk = Color(0xFFF1F5F9)
private val HeliumError = Color(0xFFF87171)

private val HeliumColors = darkColorScheme(
    primary = HeliumCyan,
    onPrimary = HeliumOnCyan,
    background = ObsidianBg,
    surface = ObsidianCard,
    onBackground = HeliumInk,
    onSurface = HeliumInk,
)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme(colorScheme = HeliumColors) {
                HeliumAndroidScreen()
            }
        }
    }
}

private fun validUsername(raw: String): Boolean {
    val s = raw.trim()
    return s.length in 3..16 && s.all { it.isLetterOrDigit() || it == '_' }
}

@Composable
private fun HeliumAndroidScreen() {
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("helium_prefs", Context.MODE_PRIVATE) }
    val scope = rememberCoroutineScope()

    var username by remember { mutableStateOf(prefs.getString("username", "HeliumPlayer") ?: "HeliumPlayer") }
    var serverAddress by remember { mutableStateOf(prefs.getString("server", "") ?: "") }
    var lowSpec by remember { mutableStateOf(prefs.getBoolean("low_spec", true)) }
    var pregen by remember { mutableStateOf(prefs.getBoolean("pregen", false)) }
    var resourcesReady by remember { mutableStateOf(ResourceInstaller.isReady(context.filesDir)) }
    var busy by remember { mutableStateOf(false) }
    var progress by remember { mutableStateOf<InstallProgress?>(null) }
    var errorText by remember { mutableStateOf<String?>(null) }
    var logDialogText by remember { mutableStateOf<String?>(null) }
    var crashReport by remember { mutableStateOf<CrashReportInfo?>(null) }
    val lifecycleOwner = LocalLifecycleOwner.current

    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                crashReport = ResourceInstaller.detectUnseenCrash(context.filesDir)
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    fun savePrefs() {
        prefs.edit()
            .putString("username", username.trim())
            .putString("server", serverAddress.trim())
            .putBoolean("low_spec", lowSpec)
            .putBoolean("pregen", pregen)
            .apply()
    }

    fun launchGame() {
        if (!validUsername(username)) {
            errorText = "Username must be 3–16 letters, numbers, or underscores."
            return
        }
        savePrefs()
        errorText = null

        if (!ResourceInstaller.isReady(context.filesDir)) {
            busy = true
            scope.launch {
                try {
                    withContext(Dispatchers.IO) {
                        ResourceInstaller.installOrRepair(context.filesDir) { p ->
                            progress = p
                        }
                    }
                    resourcesReady = ResourceInstaller.isReady(context.filesDir)
                    ResourceInstaller.writeLaunchArgs(
                        context.filesDir,
                        username,
                        serverAddress,
                        lowSpec,
                        pregen,
                    )
                    ResourceInstaller.markGameLaunch(context.filesDir)
                    context.startActivity(Intent(context, HeliumGameActivity::class.java))
                } catch (err: Throwable) {
                    errorText = err.message ?: "Failed to install 26.4.1 resources."
                    resourcesReady = ResourceInstaller.isReady(context.filesDir)
                } finally {
                    busy = false
                    progress = null
                }
            }
        } else {
            ResourceInstaller.writeLaunchArgs(
                context.filesDir,
                username,
                serverAddress,
                lowSpec,
                pregen,
            )
            ResourceInstaller.markGameLaunch(context.filesDir)
            context.startActivity(Intent(context, HeliumGameActivity::class.java))
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colors = listOf(Color(0xFF060A12), Color(0xFF0B1424), Color(0xFF070B13)),
                ),
            ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 28.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            // Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(46.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(HeliumCyan),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "He",
                        color = HeliumOnCyan,
                        fontWeight = FontWeight.ExtraBold,
                        fontSize = 20.sp,
                    )
                }
                Spacer(modifier = Modifier.width(14.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "HELIUM LAUNCHER",
                        color = HeliumInk,
                        fontWeight = FontWeight.Bold,
                        fontSize = 20.sp,
                    )
                    Text(
                        text = "v${BuildConfig.VERSION_NAME} · Minecraft 26.4.1 · Rust ARM64",
                        color = HeliumMuted,
                        fontSize = 12.sp,
                    )
                }
            }

            // Account & Quick Play Card
            ObsidianCardSection(title = "PLAYER & WORLD") {
                OutlinedTextField(
                    value = username,
                    onValueChange = { if (it.length <= 16) username = it },
                    label = { Text("Offline Username") },
                    singleLine = true,
                    enabled = !busy,
                    colors = obsidianFieldColors(),
                    modifier = Modifier.fillMaxWidth(),
                )
                if (!validUsername(username)) {
                    Text(
                        text = "Use 3–16 characters: A-Z, 0-9, or _",
                        color = HeliumAmber,
                        fontSize = 12.sp,
                    )
                }
                OutlinedTextField(
                    value = serverAddress,
                    onValueChange = { serverAddress = it },
                    label = { Text("Direct Server (optional, host:port)") },
                    placeholder = { Text("Leave blank for Main Menu") },
                    singleLine = true,
                    enabled = !busy,
                    colors = obsidianFieldColors(),
                    modifier = Modifier.fillMaxWidth(),
                )
                ToggleRow(
                    title = "Low-Spec Battery Mode",
                    subtitle = "Caps texture budgets for smoother mobile thermals",
                    checked = lowSpec,
                    enabled = !busy,
                    onCheckedChange = { lowSpec = it },
                )
                ToggleRow(
                    title = "Enable /pregen Command",
                    subtitle = "World chunk pre-generation tools in singleplayer",
                    checked = pregen,
                    enabled = !busy,
                    onCheckedChange = { pregen = it },
                )
            }

            // Resources Status Card
            ObsidianCardSection(title = "26.4.1 ASSETS & HELIUM MODS") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = if (resourcesReady) "Resources Installed" else "Bundle Download Required",
                            color = if (resourcesReady) HeliumGreen else HeliumAmber,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 15.sp,
                        )
                        Text(
                            text = if (resourcesReady) {
                                "Includes 60 built-in Helium Mods (Right Shift / Touch Deck)."
                            } else {
                                "Fetches verified 26.4.1.tar.zst (~455 MB) on first launch."
                            },
                            color = HeliumMuted,
                            fontSize = 12.sp,
                        )
                    }
                    if (!busy && resourcesReady) {
                        TextButton(
                            onClick = {
                                busy = true
                                errorText = null
                                scope.launch {
                                    try {
                                        withContext(Dispatchers.IO) {
                                            ResourceInstaller.installOrRepair(context.filesDir) { p ->
                                                progress = p
                                            }
                                        }
                                        resourcesReady = ResourceInstaller.isReady(context.filesDir)
                                    } catch (err: Throwable) {
                                        errorText = err.message ?: "Repair failed."
                                    } finally {
                                        busy = false
                                        progress = null
                                    }
                                }
                            },
                        ) {
                            Text("Verify", color = HeliumCyan)
                        }
                    }
                }

                val currentProgress = progress
                if (currentProgress != null) {
                    Spacer(modifier = Modifier.height(6.dp))
                    Text(
                        text = "${currentProgress.stage}: ${currentProgress.detail}",
                        color = HeliumInk,
                        fontSize = 12.sp,
                    )
                    LinearProgressIndicator(
                        progress = { currentProgress.fraction },
                        color = HeliumCyan,
                        trackColor = Color(0xFF1E293B),
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(8.dp)
                            .clip(RoundedCornerShape(4.dp)),
                    )
                }
            }

            if (errorText != null) {
                Surface(
                    color = Color(0x28F87171),
                    shape = RoundedCornerShape(12.dp),
                    border = BorderStroke(1.dp, HeliumError.copy(alpha = 0.5f)),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = errorText ?: "",
                        color = HeliumError,
                        fontSize = 13.sp,
                        modifier = Modifier.padding(14.dp),
                    )
                }
            }

            Button(
                onClick = { launchGame() },
                enabled = !busy,
                shape = RoundedCornerShape(14.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = HeliumCyan,
                    contentColor = HeliumOnCyan,
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp),
            ) {
                Text(
                    text = when {
                        busy -> "PREPARING HELIUM 26.4.1…"
                        resourcesReady -> "PLAY HELIUM 26.4.1"
                        else -> "DOWNLOAD & PLAY 26.4.1"
                    },
                    fontWeight = FontWeight.Bold,
                    fontSize = 16.sp,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedButton(
                    onClick = { logDialogText = ResourceInstaller.readLatestLog(context.filesDir) },
                    border = BorderStroke(1.dp, ObsidianBorder),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.weight(1f),
                ) {
                    Text("View Log", color = HeliumInk)
                }
                OutlinedButton(
                    onClick = { openUrl(context, "https://discord.gg/XPvfYMz8p3") },
                    border = BorderStroke(1.dp, ObsidianBorder),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.weight(1f),
                ) {
                    Text("Discord", color = HeliumCyan)
                }
                OutlinedButton(
                    onClick = { openUrl(context, "https://github.com/brdshado/Helium-Launcher") },
                    border = BorderStroke(1.dp, ObsidianBorder),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.weight(1f),
                ) {
                    Text("GitHub", color = HeliumInk)
                }
            }

            Text(
                text = "Unofficial fork of Horizon (LGPL-3.0 / MIT). Not affiliated with Mojang, Microsoft, or Horizon.",
                color = HeliumMuted,
                fontSize = 11.sp,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
    }

    if (crashReport != null) {
        val activeCrash = crashReport!!
        AlertDialog(
            onDismissRequest = {
                ResourceInstaller.acknowledgeCrash(context.filesDir, activeCrash.marker)
                crashReport = null
            },
            containerColor = ObsidianCard,
            title = { Text("Game Crash Detected", color = HeliumError, fontWeight = FontWeight.Bold) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = activeCrash.summary,
                        color = HeliumInk,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                    )
                    Text(
                        text = activeCrash.fullDiagnostics,
                        color = HeliumMuted,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 11.sp,
                        modifier = Modifier
                            .height(220.dp)
                            .verticalScroll(rememberScrollState()),
                    )
                }
            },
            confirmButton = {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    TextButton(onClick = { copyLogs(context, activeCrash.fullDiagnostics) }) {
                        Text("Copy Logs", color = HeliumCyan)
                    }
                    TextButton(onClick = { shareLogs(context, activeCrash.fullDiagnostics) }) {
                        Text("Share Logs", color = HeliumGreen)
                    }
                    TextButton(
                        onClick = {
                            ResourceInstaller.acknowledgeCrash(context.filesDir, activeCrash.marker)
                            crashReport = null
                        },
                    ) {
                        Text("Dismiss", color = HeliumInk)
                    }
                }
            },
        )
    }

    if (logDialogText != null) {
        val activeLog = logDialogText ?: ""
        AlertDialog(
            onDismissRequest = { logDialogText = null },
            containerColor = ObsidianCard,
            title = { Text("Latest Game Log", color = HeliumInk) },
            text = {
                Text(
                    text = activeLog,
                    color = HeliumMuted,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 11.sp,
                    modifier = Modifier
                        .height(240.dp)
                        .verticalScroll(rememberScrollState()),
                )
            },
            confirmButton = {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    TextButton(onClick = { copyLogs(context, activeLog) }) {
                        Text("Copy Logs", color = HeliumCyan)
                    }
                    TextButton(onClick = { shareLogs(context, activeLog) }) {
                        Text("Share Logs", color = HeliumGreen)
                    }
                    TextButton(onClick = { logDialogText = null }) {
                        Text("Close", color = HeliumInk)
                    }
                }
            },
        )
    }
}

@Composable
private fun ObsidianCardSection(
    title: String,
    content: @Composable () -> Unit,
) {
    Card(
        colors = CardDefaults.cardColors(containerColor = ObsidianCard),
        border = BorderStroke(1.dp, ObsidianBorder),
        shape = RoundedCornerShape(16.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = title,
                color = HeliumCyan,
                fontWeight = FontWeight.Bold,
                fontSize = 11.sp,
                letterSpacing = 1.2.sp,
            )
            content()
        }
    }
}

@Composable
private fun ToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    enabled: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = title, color = HeliumInk, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            Text(text = subtitle, color = HeliumMuted, fontSize = 12.sp)
        }
        Switch(
            checked = checked,
            enabled = enabled,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = HeliumOnCyan,
                checkedTrackColor = HeliumCyan,
            ),
        )
    }
}

@Composable
private fun obsidianFieldColors() = OutlinedTextFieldDefaults.colors(
    focusedBorderColor = HeliumCyan,
    unfocusedBorderColor = Color(0xFF283548),
    focusedLabelColor = HeliumCyan,
    unfocusedLabelColor = HeliumMuted,
    focusedTextColor = HeliumInk,
    unfocusedTextColor = HeliumInk,
)

private fun openUrl(context: Context, url: String) {
    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
}

private fun copyLogs(context: Context, text: String) {
    val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    clipboard.setPrimaryClip(ClipData.newPlainText("Helium Launcher Logs", text))
    Toast.makeText(context, "Logs copied to clipboard", Toast.LENGTH_SHORT).show()
}

private fun shareLogs(context: Context, text: String) {
    val shareIntent = Intent(Intent.ACTION_SEND).apply {
        type = "text/plain"
        putExtra(Intent.EXTRA_SUBJECT, "Helium Launcher Crash & Game Logs")
        putExtra(Intent.EXTRA_TEXT, text)
    }
    context.startActivity(Intent.createChooser(shareIntent, "Share Helium Launcher Logs"))
}
