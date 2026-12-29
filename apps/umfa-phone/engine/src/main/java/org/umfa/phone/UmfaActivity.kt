// SPDX-License-Identifier: GPL-3.0-or-later
package org.umfa.phone

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import org.kde.kdeconnect.BackgroundService
import org.kde.kdeconnect.ui.MainActivity
import org.umfa.phone.ui.PairScreen
import org.umfa.phone.ui.UmfaTheme

/** What the launcher opens: Umfa's screens, over KDE Connect's engine. */
class UmfaActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        setContent {
            UmfaTheme {
                // For now the list of computers, and all that follows pairing, is KDE's
                PairScreen(onPick = { startActivity(Intent(this, MainActivity::class.java)) })
            }
        }
    }

    override fun onStart() {
        super.onStart()
        // KDE's first screen started this; it no longer comes first
        BackgroundService.Start(this)
    }
}
