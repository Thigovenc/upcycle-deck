import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "io.github.thigovenc.upcycledeck"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.github.thigovenc.upcycledeck"
        // Android 7.0: old phones are the whole point.
        minSdk = 24
        targetSdk = 35
        versionCode = 2
        versionName = "0.1.1"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

// Almost no runtime libraries on purpose: the app stays small and fast on old hardware.
dependencies {
    // Reads QR codes. Plain Java, so it works without Google services.
    implementation("com.google.zxing:core:3.6.0")
    testImplementation("junit:junit:4.13.2")
}
