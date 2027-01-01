plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "prust"
    compileSdk = 36

    defaultConfig {
        applicationId = "@ID@"
        resValue("string", "app_name", "@NOM@")
        minSdk = 26
        targetSdk = 36
        versionCode = @CODE@
        versionName = "@VERSION@"
        //@PUSH_VALUES@
        //@CALLS_FILTER@
    }
    //@CALLS_PACKING@

    // Clé du Play Store, donnée par `p-rust build play`. Sinon, signature d'essai.
    val playKey: String? = System.getenv("P_RUST_KEY")
    signingConfigs {
        if (playKey != null) {
            create("play") {
                storeFile = file(playKey)
                storePassword = System.getenv("P_RUST_KEY_PASSWORD")
                keyAlias = System.getenv("P_RUST_KEY_ALIAS")
                keyPassword = System.getenv("P_RUST_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.getByName(if (playKey != null) "play" else "debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures { compose = true }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2024.12.01"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    implementation("com.squareup.okhttp3:okhttp-dnsoverhttps:4.12.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.media3:media3-exoplayer:1.5.1")
    implementation("androidx.media3:media3-datasource-okhttp:1.5.1")
    //@PUSH_LIBRARY@
    //@CALLS_LIBRARY@
}
