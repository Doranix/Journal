plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "io.nindor.journal"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.nindor.journal"
        minSdk = 26
        targetSdk = 35
        versionCode = 40100
        versionName = "4.1.0"

        vectorDrawables {
            useSupportLibrary = true
        }
    }

    val keystorePath = System.getenv("JOURNAL_KEYSTORE_PATH")
    val hasReleaseSigning = !keystorePath.isNullOrBlank() && file(keystorePath).exists()
    val isCiRelease = System.getenv("CI") == "true" || System.getenv("REQUIRE_RELEASE_SIGNING") == "true"

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = file(keystorePath!!)
                storePassword = System.getenv("JOURNAL_KEYSTORE_PASSWORD") ?: ""
                keyAlias = System.getenv("JOURNAL_KEY_ALIAS") ?: ""
                keyPassword = System.getenv("JOURNAL_KEY_PASSWORD") ?: ""
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            signingConfig = if (hasReleaseSigning) {
                signingConfigs.getByName("release")
            } else if (isCiRelease) {
                throw GradleException("Release keystore is missing in CI (JOURNAL_KEYSTORE_PATH not set or file not found). Refusing to fall back to debug key.")
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.10.01")
    implementation(composeBom)

    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-core")

    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    implementation("androidx.work:work-runtime-ktx:2.9.1")

    // UniFFI Kotlin runtime (JNA)
    implementation("net.java.dev.jna:jna:5.15.0@aar")

    // Offline QR scanner for LAN pairing (zero Google Play Services dependency)
    implementation("com.journeyapps:zxing-android-embedded:4.3.0")
}
