import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "app.downtrail.remote"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        applicationId = "app.downtrail.remote"
        minSdk = 26
        targetSdk = 37
        versionCode = 2
        versionName = "0.6.1"
    }
    // One debug key however the build is started (script or editor), so a phone takes the
    // next APK as an update.
    val shared = File(System.getProperty("user.home"), "android-tools/android-home/debug.keystore")
    if (shared.exists()) signingConfigs.getByName("debug").storeFile = shared
    // The release key and its password stay outside the repository. A build without them
    // still works, and leaves the release APK unsigned.
    val secrets = File(System.getProperty("user.home"), "android-tools/signing/release.properties")
    if (secrets.exists()) {
        val keys = Properties().apply { secrets.inputStream().use(::load) }
        signingConfigs.create("release") {
            storeFile = secrets.parentFile.resolve(keys.getProperty("storeFile"))
            storePassword = keys.getProperty("password")
            keyAlias = keys.getProperty("keyAlias")
            keyPassword = keys.getProperty("password")
        }
        buildTypes.getByName("release").signingConfig = signingConfigs.getByName("release")
    }
    // Shrunk and optimised: Compose runs noticeably better than from the raw build.
    buildTypes.getByName("release") {
        isMinifyEnabled = true
        isShrinkResources = true
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
    }
    buildFeatures { compose = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

// The newest build is always at android/dist, wherever the build folder is.
val copyApk = tasks.register<Copy>("copyDebugApk") {
    from(layout.buildDirectory.file("outputs/apk/debug/app-debug.apk"))
    into(rootProject.layout.projectDirectory.dir("dist"))
    rename { "downtrail-remote-debug.apk" }
}
tasks.matching { it.name == "assembleDebug" }.configureEach { finalizedBy(copyApk) }

val copyReleaseApk = tasks.register<Copy>("copyReleaseApk") {
    from(layout.buildDirectory.file("outputs/apk/release/app-release.apk"))
    into(rootProject.layout.projectDirectory.dir("dist"))
    rename { "downtrail-remote.apk" }
}
tasks.matching { it.name == "assembleRelease" }.configureEach { finalizedBy(copyReleaseApk) }

dependencies {
    val compose = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(compose)
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("com.journeyapps:zxing-android-embedded:4.3.0")

    testImplementation("junit:junit:4.13.2")
    // Android's own org.json is only a stub on the build machine.
    testImplementation("org.json:json:20250517")
}
