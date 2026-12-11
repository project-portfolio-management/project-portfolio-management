// MD-3, MA-8.4: nothing the app keeps is in a cloud backup or a device transfer. The token store and the server
// settings are both private SharedPreferences files, so the rules must exclude the shared preferences (and everything
// else), in each section, and include nothing. This reads the files the build packages; it does not run a backup.
package io.github.projectportfoliomanagement.mobile.app

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

class BackupRulesTest {
    private val main = File("src/main")

    private fun parse(path: String): Element {
        val file = File(main, path)
        assertTrue("${file.absolutePath} exists", file.isFile)
        return DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file).documentElement
    }

    private fun children(parent: Element, tag: String): List<Element> {
        val nodes = parent.getElementsByTagName(tag)
        return (0 until nodes.length).map { nodes.item(it) as Element }
    }

    /** The domains a section excludes whole (no path, or the path `.`). */
    private fun excludedWhole(section: Element): Set<String> =
        children(section, "exclude")
            .filter { it.getAttribute("path").let { path -> path.isEmpty() || path == "." } }
            .map { it.getAttribute("domain") }
            .toSet()

    private fun check(name: String, section: Element) {
        assertEquals("$name includes nothing", 0, children(section, "include").size)
        val excluded = excludedWhole(section)
        assertTrue("$name excludes the shared preferences (tokens, server settings): $excluded", "sharedpref" in excluded)
        assertTrue("$name excludes the app's root: $excluded", "root" in excluded)
    }

    @Test fun theManifestTurnsBackupOffAndNamesBothRuleFiles() {
        val application = children(parse("AndroidManifest.xml"), "application").single()
        assertEquals("false", application.getAttribute("android:allowBackup"))
        assertEquals("@xml/backup_rules", application.getAttribute("android:fullBackupContent"))
        assertEquals("@xml/data_extraction_rules", application.getAttribute("android:dataExtractionRules"))
    }

    @Test fun theOlderBackupRulesExcludeEverything() {
        check("backup_rules.xml", parse("res/xml/backup_rules.xml"))
    }

    @Test fun cloudBackupAndDeviceTransferExcludeEverything() {
        val rules = parse("res/xml/data_extraction_rules.xml")
        for (tag in listOf("cloud-backup", "device-transfer")) {
            check("data_extraction_rules.xml $tag", children(rules, tag).single())
        }
    }

    @Test fun whatTheAppKeepsIsOnlyInSharedPreferences() {
        // The rule above covers these two stores only while they stay SharedPreferences files.
        val sources = File(main, "kotlin").walkTopDown().filter { it.extension == "kt" }.toList()
        assertTrue("the sources were read", sources.size > 5)
        val calls = sources.sumOf { Regex("getSharedPreferences\\(").findAll(it.readText()).count() }
        val stores = sources.flatMap { file ->
            Regex("getSharedPreferences\\(\"([a-z_]+)\"").findAll(file.readText()).map { it.groupValues[1] }
        }.toSet()
        assertEquals(setOf("tokens", "server_settings"), stores)
        // A store opened through a constant would not be named above: every call must be one of the two.
        assertEquals("every getSharedPreferences call names its file", 2, calls)
        val elsewhere = sources.filter { file ->
            val text = file.readText()
            listOf(
                "openFileOutput", "preferencesDataStore", "dataStore", "Room.databaseBuilder", "getExternalFilesDir",
                "SQLiteOpenHelper", "filesDir", "cacheDir", "getDatabasePath", "noBackupFilesDir", "FileOutputStream",
            )
                .any { it in text }
        }
        assertTrue("no other store: ${elsewhere.map { it.name }}", elsewhere.isEmpty())
    }
}
