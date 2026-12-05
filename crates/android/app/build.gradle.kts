// The Android app around libwashi.so: GameActivity hosts the GPUI window.
// scripts/android.sh builds the library into target/android/jniLibs first.
plugins {
    id("com.android.application")
}

android {
    namespace = "dev.malikov.washi"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.malikov.washi"
        minSdk = 31
        targetSdk = 36
        versionCode = 1
        versionName = "1.5.2"
        ndk { abiFilters += listOf("arm64-v8a") }
    }

    sourceSets["main"].jniLibs.srcDirs("../../../target/android/jniLibs")

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        // The library is stripped by scripts/android.sh as needed.
        jniLibs.keepDebugSymbols += "**/libwashi.so"
        jniLibs.useLegacyPackaging = true
    }
}

dependencies {
    implementation("androidx.games:games-activity:4.4.0")
    // One Kotlin standard library for AppCompat and its old dependencies.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.core:core:1.13.1")
}
