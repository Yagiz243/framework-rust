plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "rust.ui"
    compileSdk = 35

    defaultConfig {
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1"
    }

    // Une variante par application Rust ; le code Kotlin est le même pour toutes.
    flavorDimensions += "app"
    productFlavors {
        create("compteur") {
            dimension = "app"
            applicationId = "framework.rust.compteur"
            resValue("string", "app_name", "Compteur")
        }
        create("taches") {
            dimension = "app"
            applicationId = "framework.rust.taches"
            resValue("string", "app_name", "Mes tâches")
        }
        create("boutique") {
            dimension = "app"
            applicationId = "framework.rust.boutique"
            resValue("string", "app_name", "Boutique")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            // Signature d'essai : à remplacer avant une publication sur le Play Store.
            signingConfig = signingConfigs.getByName("debug")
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
    implementation("androidx.compose.material:material-icons-core")
    implementation("androidx.activity:activity-compose:1.9.3")
}
