// SPDX-License-Identifier: GPL-3.0-or-later
// Umfa's screens. They know nothing of KDE Connect (docs/PHONE-APP.md).
// The plugins' versions come from the app's build (../engine).

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "org.umfa.phone.ui"
    compileSdk = 37
    defaultConfig {
        minSdk = 23
    }
    buildFeatures {
        compose = true
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

dependencies {
    implementation(libs.androidx.compose.material3)
}
