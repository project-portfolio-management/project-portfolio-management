// The service's wire shapes and calls (MA-1, MA-3). The tests are plain JUnit, with no device and no Robolectric.
//
// An Android library, though it uses no Android class: lint's NewApi check does not read a plain JVM module, so a call that an
// older Android lacks went unseen here (AU-128), and the tests run on the build machine's Java, which has it.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "io.github.projectportfoliomanagement.mobile.api"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    buildTypes.named("debug") {
        enableUnitTestCoverage = providers.gradleProperty("ppmCoverage").isPresent
    }
    // The app's, so that lint knows the oldest Android these calls must work on.
    defaultConfig { minSdk = 24 }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
        isCoreLibraryDesugaringEnabled = true
    }
}

kotlin {
    explicitApi()
    compilerOptions { jvmTarget.set(JvmTarget.JVM_17) }
}

dependencies {
    coreLibraryDesugaring(libs.desugar.jdk.libs)
    api(libs.kotlinx.serialization.json)
    implementation(libs.okhttp)
    testImplementation(libs.junit)
    testImplementation(libs.okhttp.mockwebserver)
}
