plugins {
    alias(libs.plugins.android.application)
}

android {
    namespace = "com.simple_gm_assistant.simple_gm_assistant"
    compileSdk {
        version = release(36) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        applicationId = "com.simple_gm_assistant.simple_gm_assistant"
        minSdk = 31
        targetSdk = 36
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("debug")
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        viewBinding = true
    }
}

tasks.register<Exec>("buildRustLibraryDbg") {
    workingDir("../..")
    val androidHome = System.getenv("ANDROID_HOME") ?: System.getenv("ANDROID_SDK_ROOT") ?: ""
    val androidJar = System.getenv("ANDROID_JAR") ?: "";
    val androidPlatform = System.getenv("ANDROID_PLATFORM") ?: "";
    environment("ANDROID_HOME", androidHome)
    environment("ANDROID_JAR", androidJar)
    environment("ANDROID_PLATFORM", androidPlatform)
    commandLine(
        "cargo", "ndk",
        "-o", "AndroidApp/app/src/main/jniLibs/",
        "-t", "arm64-v8a",
        "-t", "x86_64-linux-android",
        "build",
        "--lib",
        "--features", "log-debug",
        "--features", "devdata",
    )
}

tasks.register<Exec>("buildRustLibrary") {
    workingDir("../..")
    val androidHome = System.getenv("ANDROID_HOME") ?: System.getenv("ANDROID_SDK_ROOT") ?: ""
    val androidJar = System.getenv("ANDROID_JAR") ?: "";
    val androidPlatform = System.getenv("ANDROID_PLATFORM") ?: "";
    environment("ANDROID_HOME", androidHome)
    environment("ANDROID_JAR", androidJar)
    environment("ANDROID_PLATFORM", androidPlatform)
    commandLine(
        "cargo", "ndk",
        "-o", "AndroidApp/app/src/main/jniLibs/",
        "-t", "arm64-v8a",
        "-t", "x86_64-linux-android",
        "build",
        "--lib",
        "--release",
    )
}

tasks.whenTaskAdded {
    if (name == "assembleDebug") {
        dependsOn("buildRustLibraryDbg")
    } else if (name == "assembleRelease") {
        dependsOn("buildRustLibrary")
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.appcompat)
    implementation(libs.material)
    implementation(libs.androidx.constraintlayout)
    testImplementation(libs.junit)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.espresso.core)
    implementation(libs.androidx.startup.runtime)
}
