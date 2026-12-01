// The one activity: edge to edge, light or dark with the system, and the target of the sign-in redirect.
package io.github.projectportfoliomanagement.mobile.app

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import java.net.URI

class MainActivity : ComponentActivity() {
    private val graph get() = (application as PpmApplication).graph

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // MA-8.8: keep record text out of screenshots, screen recordings and the Recents switcher.
        window.setFlags(WindowManager.LayoutParams.FLAG_SECURE, WindowManager.LayoutParams.FLAG_SECURE)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            setRecentsScreenshotEnabled(false)
        }
        enableEdgeToEdge()
        if (savedInstanceState == null) receive(intent)
        setContent { PpmTheme { PpmApp(graph) } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    private fun receive(intent: Intent?) {
        val data = intent?.data ?: return
        if (intent.action != Intent.ACTION_VIEW || data.scheme != ServerSettings.REDIRECT_SCHEME) return
        val expected = runCatching {
            graph.settings?.redirectUri?.let(::URI)
        }.getOrNull()
        if (expected != null && (data.host.orEmpty() != expected.host.orEmpty() || data.path.orEmpty() != expected.path.orEmpty())) {
            return
        }
        graph.redirect = data.toString()
    }
}
