// The Android app around libwashi.so: GameActivity hosts the GPUI window.
// scripts/android.sh builds the library into target/android/jniLibs first.
plugins {
    id("com.android.application")
}

// The version is the workspace's, in Cargo.toml: the one place it is set.
val washiVersion: String = rootDir.resolve("../../Cargo.toml").readLines()
    .dropWhile { it.trim() != "[workspace.package]" }
    .first { it.trim().startsWith("version") }
    .substringAfter('"').substringBefore('"')

// The upload key for Play, when the environment names it (CI, or a
// release made by hand); without it a release build gets the debug key.
val uploadKeystore: String? = System.getenv("WASHI_ANDROID_KEYSTORE")?.takeIf { it.isNotEmpty() }

android {
    namespace = "dev.malikov.washi"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.malikov.washi"
        minSdk = 31
        targetSdk = 36
        // Each Play upload needs a higher versionCode; CI passes one.
        versionCode = System.getenv("WASHI_VERSION_CODE")?.toInt() ?: 1
        versionName = washiVersion
        ndk { abiFilters += listOf("arm64-v8a") }
    }

    signingConfigs {
        if (uploadKeystore != null) {
            create("upload") {
                storeFile = file(uploadKeystore)
                storePassword = System.getenv("WASHI_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("WASHI_ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("WASHI_ANDROID_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("upload") ?: signingConfigs.getByName("debug")
        }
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
