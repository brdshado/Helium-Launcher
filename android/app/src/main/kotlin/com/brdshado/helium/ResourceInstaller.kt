package com.brdshado.helium

import com.github.luben.zstd.ZstdInputStream
import org.apache.commons.compress.archivers.tar.TarArchiveInputStream
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

data class InstallProgress(
    val stage: String,
    val fraction: Float,
    val detail: String,
)

data class CrashReportInfo(
    val marker: String,
    val summary: String,
    val fullDiagnostics: String,
)

object ResourceInstaller {
    private const val MANIFEST_URL =
        "https://github.com/brdshado/Helium-Launcher/releases/download/resources-v2/26.4.1.json"
    private const val FALLBACK_BUNDLE_URL =
        "https://github.com/brdshado/Helium-Launcher/releases/download/resources-v2/26.4.1.tar.zst"
    private const val MAX_REDIRECTS = 10

    fun resourcesDir(filesDir: File): File = File(filesDir, "resources")

    fun gameDir(filesDir: File): File = File(filesDir, "game")

    fun homeDir(filesDir: File): File = File(filesDir, "home")

    fun isReady(filesDir: File): Boolean {
        val dir = resourcesDir(filesDir)
        return File(dir, "horizon-resources.json").isFile &&
            File(dir, "assets").isDirectory &&
            File(dir, "data").isDirectory
    }

    fun writeLaunchArgs(
        filesDir: File,
        username: String,
        serverAddress: String,
        lowSpec: Boolean,
        pregen: Boolean,
    ) {
        val game = gameDir(filesDir).apply { mkdirs() }
        val home = homeDir(filesDir).apply { mkdirs() }
        val resources = resourcesDir(filesDir).apply { mkdirs() }

        val args = buildList {
            add("--resources")
            add(resources.absolutePath)
            add("--home")
            add(home.absolutePath)
            add("--game-dir")
            add(game.absolutePath)
            val cleanUser = username.trim()
            if (cleanUser.isNotEmpty()) {
                add("--name")
                add(cleanUser)
            }
            val cleanServer = serverAddress.trim()
            if (cleanServer.isNotEmpty()) {
                add("--server")
                add(cleanServer)
            }
            if (lowSpec) {
                add("--low-spec")
            }
            if (pregen) {
                add("--pregen")
            }
        }
        File(filesDir, "android-launch-args.txt").writeText(args.joinToString("\n"), Charsets.UTF_8)
    }

    fun markGameLaunch(filesDir: File) {
        val home = homeDir(filesDir).apply { mkdirs() }
        File(home, ".game-launching").writeText(System.currentTimeMillis().toString(), Charsets.UTF_8)
    }

    fun acknowledgeCrash(filesDir: File, marker: String) {
        val home = homeDir(filesDir).apply { mkdirs() }
        File(home, ".last-seen-crash").writeText(marker, Charsets.UTF_8)
    }

    fun detectUnseenCrash(filesDir: File, maxChars: Int = 12000): CrashReportInfo? {
        val home = homeDir(filesDir)
        val seenMarker = File(home, ".last-seen-crash")
            .takeIf { it.isFile }
            ?.readText(Charsets.UTF_8)
            ?.trim()
        val launchTime = File(home, ".game-launching")
            .takeIf { it.isFile }
            ?.readText(Charsets.UTF_8)
            ?.trim()
            ?.toLongOrNull() ?: 0L

        val newestCrash = File(home, "crash-reports")
            .takeIf { it.isDirectory }
            ?.listFiles { f -> f.isFile && f.name.endsWith(".txt") }
            ?.maxByOrNull { it.lastModified() }

        if (newestCrash != null) {
            val marker = "crash:${newestCrash.name}:${newestCrash.lastModified()}"
            if (marker != seenMarker && (launchTime == 0L || newestCrash.lastModified() >= launchTime - 2000L)) {
                val crashText = newestCrash.readText(Charsets.UTF_8)
                val logTail = readLatestLog(filesDir, 4000)
                val combined = buildString {
                    append("=== Crash Report: ${newestCrash.name} ===\n")
                    append(crashText.take(maxChars))
                    if (logTail != "No game log yet.") {
                        append("\n\n=== Latest Log ===\n")
                        append(logTail)
                    }
                }
                val summary = crashText.lines()
                    .firstOrNull { it.startsWith("Description:") || it.startsWith("panicked at") || it.contains("Error", ignoreCase = true) }
                    ?: "The game closed unexpectedly (${newestCrash.name})."
                return CrashReportInfo(marker, summary, combined)
            }
        }

        val androidCrash = File(home, "android-crash.txt")
        if (androidCrash.isFile) {
            val marker = "android:${androidCrash.lastModified()}"
            if (marker != seenMarker) {
                val text = androidCrash.readText(Charsets.UTF_8)
                val logTail = readLatestLog(filesDir, 4000)
                val combined = "=== Android Crash ===\n$text\n\n=== Latest Log ===\n$logTail"
                val summary = text.lines().firstOrNull { it.isNotBlank() } ?: "Android game process crashed."
                return CrashReportInfo(marker, summary, combined.takeLast(maxChars))
            }
        }

        val logFile = File(home, "logs/latest.log")
        if (logFile.isFile && launchTime > 0L && logFile.lastModified() >= launchTime - 2000L) {
            val text = logFile.readText(Charsets.UTF_8)
            val hasFatal = text.contains("panicked at", ignoreCase = true) ||
                text.contains("[ERROR]", ignoreCase = true) ||
                text.contains("FATAL", ignoreCase = true)
            if (hasFatal) {
                val marker = "log:${logFile.lastModified()}"
                if (marker != seenMarker) {
                    val summary = text.lines()
                        .lastOrNull { it.contains("panicked at", true) || it.contains("[ERROR]", true) || it.contains("FATAL", true) }
                        ?: "Game exited with errors."
                    return CrashReportInfo(marker, summary, readLatestLog(filesDir, maxChars))
                }
            }
        }
        return null
    }

    fun readLatestLog(filesDir: File, maxChars: Int = 12000): String {
        val home = homeDir(filesDir)
        val logFile = File(home, "logs/latest.log")
        val newestCrash = File(home, "crash-reports")
            .takeIf { it.isDirectory }
            ?.listFiles { f -> f.isFile && f.name.endsWith(".txt") }
            ?.maxByOrNull { it.lastModified() }
        val androidCrash = File(home, "android-crash.txt").takeIf { it.isFile }

        val parts = mutableListOf<String>()
        if (androidCrash != null) {
            parts.add("=== Android Crash ===\n" + androidCrash.readText(Charsets.UTF_8))
        }
        if (newestCrash != null) {
            parts.add("=== Latest Crash Report (${newestCrash.name}) ===\n" + newestCrash.readText(Charsets.UTF_8))
        }
        if (logFile.isFile) {
            parts.add("=== Latest Game Log ===\n" + logFile.readText(Charsets.UTF_8))
        }
        if (parts.isEmpty()) {
            return "No game log yet."
        }
        val text = parts.joinToString("\n\n")
        return if (text.length > maxChars) {
            "…\n" + text.takeLast(maxChars)
        } else {
            text
        }
    }

    fun installOrRepair(filesDir: File, onProgress: (InstallProgress) -> Unit) {
        val resources = resourcesDir(filesDir)
        val cacheDir = File(filesDir, "cache").apply { mkdirs() }
        val stagingDir = File(filesDir, "resources.staging")
        val partFile = File(cacheDir, "26.4.1.tar.zst.part")
        val archiveFile = File(cacheDir, "26.4.1.tar.zst")

        onProgress(InstallProgress("Fetching manifest", 0.02f, "Contacting Helium releases…"))
        val manifestJson = JSONObject(fetchText(MANIFEST_URL))
        val rawUrl = manifestJson.optString("url", FALLBACK_BUNDLE_URL)
        val downloadUrl = rawUrl.replace(
            "github.com/BharatMC-Network/BharatMC-Horizon",
            "github.com/brdshado/Helium-Launcher",
        )
        val expectedSha256 = manifestJson.optString("sha256", "").lowercase()
        val expectedSize = manifestJson.optLong("size", -1L)

        downloadAndVerify(
            url = downloadUrl,
            partFile = partFile,
            archiveFile = archiveFile,
            expectedSize = expectedSize,
            expectedSha256 = expectedSha256,
            onProgress = onProgress,
        )

        onProgress(InstallProgress("Extracting resources", 0.72f, "Unpacking 26.4.1 assets…"))
        if (stagingDir.exists()) {
            stagingDir.deleteRecursively()
        }
        stagingDir.mkdirs()

        try {
            val totalArchiveBytes = archiveFile.length().coerceAtLeast(1L)
            CountingInputStream(BufferedInputStream(FileInputStream(archiveFile), 64 * 1024)).use { counting ->
                ZstdInputStream(counting).use { zstdIn ->
                    TarArchiveInputStream(zstdIn).use { tarIn ->
                        val canonicalStaging = stagingDir.canonicalFile
                        while (true) {
                            val entry = tarIn.nextEntry ?: break
                            val relName = entry.name.trimStart('/')
                            if (relName.isEmpty() || relName == ".") continue
                            val outFile = File(canonicalStaging, relName)
                            val canonicalOut = outFile.canonicalFile
                            val prefix = canonicalStaging.path + File.separator
                            if (canonicalOut != canonicalStaging && !canonicalOut.path.startsWith(prefix)) {
                                throw IOException("Unsafe tar entry path: ${entry.name}")
                            }
                            if (entry.isDirectory) {
                                canonicalOut.mkdirs()
                            } else {
                                canonicalOut.parentFile?.mkdirs()
                                BufferedOutputStream(FileOutputStream(canonicalOut), 64 * 1024).use { out ->
                                    tarIn.copyTo(out)
                                }
                            }
                            val pct = (counting.bytesRead.toFloat() / totalArchiveBytes.toFloat()).coerceIn(0f, 1f)
                            onProgress(
                                InstallProgress(
                                    "Extracting resources",
                                    0.72f + pct * 0.26f,
                                    "Unpacking 26.4.1 (${(pct * 100).toInt()}%)",
                                ),
                            )
                        }
                    }
                }
            }

            if (!File(stagingDir, "horizon-resources.json").isFile) {
                throw IOException("Extracted bundle missing horizon-resources.json")
            }

            onProgress(InstallProgress("Finalizing", 0.99f, "Activating resource pack…"))
            val backupDir = File(filesDir, "resources.old")
            if (backupDir.exists()) {
                backupDir.deleteRecursively()
            }
            if (resources.exists() && !resources.renameTo(backupDir)) {
                resources.deleteRecursively()
            }
            if (!stagingDir.renameTo(resources)) {
                throw IOException("Failed to move staged resources into place")
            }
            backupDir.deleteRecursively()
            archiveFile.delete()
            onProgress(InstallProgress("Ready", 1f, "26.4.1 resources ready"))
        } catch (err: Throwable) {
            stagingDir.deleteRecursively()
            throw err
        }
    }

    private fun downloadAndVerify(
        url: String,
        partFile: File,
        archiveFile: File,
        expectedSize: Long,
        expectedSha256: String,
        onProgress: (InstallProgress) -> Unit,
    ) {
        if (archiveFile.isFile && expectedSha256.isNotEmpty() && sha256Hex(archiveFile) == expectedSha256) {
            onProgress(InstallProgress("Verified cache", 0.70f, "Using verified 26.4.1 bundle"))
            return
        }

        partFile.delete()
        val conn = openFollowingRedirects(url)
        val totalBytes = if (expectedSize > 0L) expectedSize else conn.contentLengthLong
        val digest = MessageDigest.getInstance("SHA-256")
        var downloaded = 0L
        var lastReportAt = 0L

        try {
            conn.inputStream.use { rawIn ->
                BufferedInputStream(rawIn, 64 * 1024).use { input ->
                    BufferedOutputStream(FileOutputStream(partFile), 64 * 1024).use { out ->
                        val buf = ByteArray(64 * 1024)
                        while (true) {
                            val n = input.read(buf)
                            if (n <= 0) break
                            out.write(buf, 0, n)
                            digest.update(buf, 0, n)
                            downloaded += n
                            val now = System.currentTimeMillis()
                            if (now - lastReportAt >= 120L) {
                                lastReportAt = now
                                val mbDown = downloaded / (1024.0 * 1024.0)
                                val frac = if (totalBytes > 0L) {
                                    (downloaded.toFloat() / totalBytes.toFloat()).coerceIn(0f, 1f) * 0.68f
                                } else {
                                    0.35f
                                }
                                val detail = if (totalBytes > 0L) {
                                    val mbTotal = totalBytes / (1024.0 * 1024.0)
                                    String.format("%.1f / %.1f MB", mbDown, mbTotal)
                                } else {
                                    String.format("%.1f MB downloaded", mbDown)
                                }
                                onProgress(InstallProgress("Downloading 26.4.1", 0.04f + frac, detail))
                            }
                        }
                    }
                }
            }
        } catch (err: Throwable) {
            partFile.delete()
            throw err
        } finally {
            conn.disconnect()
        }

        if (expectedSize > 0L && downloaded != expectedSize) {
            partFile.delete()
            throw IOException("Bundle size mismatch: expected $expectedSize, got $downloaded")
        }
        val actualSha = digest.digest().joinToString("") { "%02x".format(it) }
        if (expectedSha256.isNotEmpty() && !actualSha.equals(expectedSha256, ignoreCase = true)) {
            partFile.delete()
            throw IOException("SHA-256 verification failed")
        }

        archiveFile.delete()
        if (!partFile.renameTo(archiveFile)) {
            throw IOException("Failed to save verified bundle archive")
        }
    }

    private fun sha256Hex(file: File): String {
        val digest = MessageDigest.getInstance("SHA-256")
        BufferedInputStream(FileInputStream(file), 64 * 1024).use { input ->
            val buf = ByteArray(64 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                digest.update(buf, 0, n)
            }
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    private fun fetchText(url: String): String {
        val conn = openFollowingRedirects(url)
        try {
            return conn.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
        } finally {
            conn.disconnect()
        }
    }

    private fun openFollowingRedirects(startUrl: String): HttpURLConnection {
        var current = startUrl
        repeat(MAX_REDIRECTS) {
            val conn = (URL(current).openConnection() as HttpURLConnection).apply {
                instanceFollowRedirects = false
                connectTimeout = 20_000
                readTimeout = 60_000
                setRequestProperty("User-Agent", "HeliumLauncher-Android/${BuildConfig.VERSION_NAME}")
            }
            val code = conn.responseCode
            if (code in 300..399) {
                val location = conn.getHeaderField("Location")
                    ?: throw IOException("Redirect without Location header from $current")
                val resolved = URL(URL(current), location).toString()
                conn.disconnect()
                current = resolved
            } else if (code in 200..299) {
                return conn
            } else {
                val msg = conn.errorStream?.bufferedReader()?.readText()?.take(200) ?: "HTTP $code"
                conn.disconnect()
                throw IOException("HTTP $code from $current: $msg")
            }
        }
        throw IOException("Too many redirects from $startUrl")
    }

    private class CountingInputStream(private val inner: BufferedInputStream) : BufferedInputStream(inner) {
        var bytesRead: Long = 0L
            private set

        override fun read(): Int {
            val b = super.read()
            if (b >= 0) bytesRead++
            return b
        }

        override fun read(b: ByteArray, off: Int, len: Int): Int {
            val n = super.read(b, off, len)
            if (n > 0) bytesRead += n
            return n
        }
    }
}
