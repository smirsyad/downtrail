plugins {
    id("com.android.application") version "9.5.3" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21" apply false
}

// Build output can go elsewhere, e.g. out of a synced folder.
System.getenv("DOWNTRAIL_ANDROID_BUILD")?.let { base ->
    allprojects { layout.buildDirectory.set(File(base, name)) }
}
