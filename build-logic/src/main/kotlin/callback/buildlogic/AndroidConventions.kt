package callback.buildlogic

import com.android.build.api.dsl.CommonExtension
import org.gradle.api.JavaVersion
import org.gradle.api.Project
import org.gradle.api.artifacts.MinimalExternalModuleDependency
import org.gradle.api.artifacts.VersionCatalog
import org.gradle.api.artifacts.VersionCatalogsExtension
import org.gradle.kotlin.dsl.getByType
import org.gradle.kotlin.dsl.withType
import org.jetbrains.kotlin.gradle.tasks.KotlinCompilationTask

internal val Project.versionCatalog: VersionCatalog
    get() = extensions.getByType<VersionCatalogsExtension>().named("libs")

internal fun VersionCatalog.intVersion(alias: String): Int = findVersion(alias).get().requiredVersion.toInt()

internal fun VersionCatalog.aarNotation(alias: String): String {
    val library: MinimalExternalModuleDependency = findLibrary(alias).get().get()
    return "${library.module}:${library.versionConstraint.requiredVersion}@aar"
}

internal fun Project.applyAndroidConventions(android: CommonExtension) {
    android.namespace = "callback.${project.name.replace('_', '.')}"
    android.compileSdk = versionCatalog.intVersion("compile-sdk")
    android.defaultConfig.minSdk = versionCatalog.intVersion("min-sdk")
    android.ndkVersion = versionCatalog.findVersion("ndk").get().requiredVersion
    android.compileOptions.sourceCompatibility = JavaVersion.VERSION_17
    android.compileOptions.targetCompatibility = JavaVersion.VERSION_17
    android.lint.warningsAsErrors = true
    android.lint.disable +=
        setOf("OldTargetApi", "ExpiredTargetSdkVersion", "AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable", "SetTextI18n", "HardcodedText")
    tasks.withType<KotlinCompilationTask<*>>().configureEach {
        compilerOptions.allWarningsAsErrors.set(true)
    }
    pluginManager.apply("org.jlleitschuh.gradle.ktlint")
}

internal fun Project.requireExplicitApi() {
    tasks.withType<KotlinCompilationTask<*>>().configureEach {
        compilerOptions.freeCompilerArgs.add("-Xexplicit-api=strict")
    }
}
