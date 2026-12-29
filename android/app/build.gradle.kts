plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.supereyes.metadiary"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.supereyes.metadiary"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        versionName = "0.3"
        ndk {
            abiFilters.add("arm64-v8a")
        }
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
    kotlinOptions {
        jvmTarget = "17"
    }
}
