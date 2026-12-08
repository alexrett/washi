// The Android app around libwashi.so: GameActivity hosts the GPUI window.
// scripts/android.sh builds the library into target/android/jniLibs first.
plugins {
    id("com.android.application")
}

// The version is the workspace's ([workspace.package] in Cargo.toml):
// 1.5.2 → versionName "1.5.2", versionCode 10502000. Play needs a new code
// for every upload, so the last three digits are for builds of the same
// version: CI sets WASHI_VERSION_CODE to 10502000 + its run number % 1000.
val cargoVersion: String = run {
    val toml = rootDir.resolve("../../Cargo.toml").readText()
    val section = toml.substringAfter("[workspace.package]").substringBefore("\n[")
    Regex("""(?m)^version\s*=\s*"([^"]+)"""").find(section)?.groupValues?.get(1)
        ?: throw GradleException("no version in [workspace.package] of Cargo.toml")
}
val cargoVersionCode: Int = System.getenv("WASHI_VERSION_CODE")?.toInt() ?: run {
    val (major, minor, patch) = cargoVersion.substringBefore('-').split('.').map { it.toInt() }
    require(minor < 100 && patch < 100) { "versionCode needs minor and patch below 100: $cargoVersion" }
    (major * 10000 + minor * 100 + patch) * 1000
}

// The upload key that signs release bundles (Play App Signing holds the app
// key). Only environment variables, so CI and a local build work the same:
//   ANDROID_UPLOAD_KEYSTORE           path to the .jks
//   ANDROID_UPLOAD_KEYSTORE_PASSWORD  its password
//   ANDROID_UPLOAD_KEY_ALIAS          default "upload"
//   ANDROID_UPLOAD_KEY_PASSWORD       default: the keystore's password
// scripts/android.sh --release fills them from ~/.washi-signing/android and
// the macOS Keychain when they are not set.
val uploadKeystore: String? = System.getenv("ANDROID_UPLOAD_KEYSTORE")?.takeIf { it.isNotBlank() }

android {
    namespace = "dev.malikov.washi"
    compileSdk = 36

    // The NDK scripts/android.sh built the library with: Gradle needs one to
    // strip the library and take out its symbols, and on its own it looks
    // only for its default version, which a CI runner may not have (the
    // bundle then shipped the 160 MB unstripped library and no symbols).
    // ndkVersion must name the same NDK, or Gradle skips both.
    System.getenv("ANDROID_NDK_HOME")?.takeIf { it.isNotBlank() }?.let { ndk ->
        ndkPath = ndk
        ndkVersion = file("$ndk/source.properties").readLines()
            .first { it.startsWith("Pkg.Revision") }.substringAfter("=").trim()
    }

    defaultConfig {
        applicationId = "dev.malikov.washi"
        minSdk = 31
        targetSdk = 36
        versionCode = cargoVersionCode
        versionName = cargoVersion
        ndk { abiFilters += listOf("arm64-v8a") }
        manifestPlaceholders["appLabel"] = "Washi"
    }

    signingConfigs {
        if (uploadKeystore != null) {
            create("upload") {
                storeFile = file(uploadKeystore)
                storePassword = System.getenv("ANDROID_UPLOAD_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_UPLOAD_KEY_ALIAS")?.takeIf { it.isNotBlank() } ?: "upload"
                keyPassword = System.getenv("ANDROID_UPLOAD_KEY_PASSWORD")?.takeIf { it.isNotBlank() }
                    ?: System.getenv("ANDROID_UPLOAD_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        // The debug app installs beside the one from Google Play (a debug
        // key can't update it), as the desktop's debug app does.
        debug {
            applicationIdSuffix = ".dev"
            manifestPlaceholders["appLabel"] = "Washi Dev"
        }
        release {
            signingConfig = signingConfigs.findByName("upload")
            // R8 shrinks AppCompat and the Kotlin library the Java side pulls
            // in (Play's technical quality bar counts DEX size). The classes
            // libwashi.so calls through JNI by name are kept in
            // proguard-rules.pro.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            // The library comes with its symbol table (scripts/android.sh
            // --release); the bundle keeps it as native debug symbols for
            // Play's crash reports and ships the library stripped.
            ndk { debugSymbolLevel = "SYMBOL_TABLE" }
        }
    }

    sourceSets["main"].jniLibs.directories.add("../../../target/android/jniLibs")

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs.useLegacyPackaging = true
    }
}

androidComponents {
    onVariants(selector().withBuildType("debug")) { variant ->
        // The debug library is stripped of debug info by scripts/android.sh
        // and keeps its symbols for readable backtraces in logcat.
        variant.packaging.jniLibs.keepDebugSymbols.add("**/libwashi.so")
    }
}

// A release bundle without the upload key would be refused by Play.
gradle.taskGraph.whenReady {
    if (uploadKeystore == null && allTasks.any { it.project == project && it.name.matches(Regex("(bundle|assemble|package)Release.*")) }) {
        throw GradleException("release builds need ANDROID_UPLOAD_KEYSTORE and ANDROID_UPLOAD_KEYSTORE_PASSWORD (see app/build.gradle.kts)")
    }
}

dependencies {
    implementation("androidx.games:games-activity:4.4.2")
    // One Kotlin standard library for AppCompat and its old dependencies.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:2.4.21"))
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.core:core:1.13.1")
}
