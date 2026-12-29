// SPDX-License-Identifier: GPL-3.0-or-later
package org.umfa.phone.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/** The colours of docs/PALETTE.md. Yellow is a fill only, with dark text on it. */
private val Yellow = Color(0xFFFFCC00)
private val OnYellow = Color(0xFF14151A)

private val Dark = darkColorScheme(
    primary = Yellow,
    onPrimary = OnYellow,
    background = Color(0xFF0E1014),
    onBackground = Color(0xFFF1F3F6),
    surface = Color(0xFF15181E),
    onSurface = Color(0xFFF1F3F6),
)

private val Light = lightColorScheme(
    primary = Yellow,
    onPrimary = OnYellow,
    background = Color(0xFFFFFFFF),
    onBackground = Color(0xFF14171C),
    surface = Color(0xFFFFFFFF),
    onSurface = Color(0xFF14171C),
)

/** Follows the phone's own light or dark setting. */
@Composable
fun UmfaTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, content = content)
}
