package callback.buildlogic

import com.android.build.api.dsl.ApplicationExtension
import com.android.build.api.dsl.LibraryExtension
import com.android.build.api.variant.ApplicationAndroidComponentsExtension
import com.android.build.api.variant.ApplicationVariant
import com.android.build.api.variant.VariantOutput
import org.gradle.api.Plugin
import org.gradle.api.Project
import org.gradle.api.provider.Provider
import org.gradle.kotlin.dsl.getByType
import java.io.File

public class BindingsPlugin : Plugin<Project> {
    override fun apply(target: Project) {
        target.applyLibraryConventions()
        target.dependencies.add("api", target.versionCatalog.aarNotation("jna"))
        target.registerRustBindings()
    }
}

public class InfrastructurePlugin : Plugin<Project> {
    override fun apply(target: Project) {
        target.applyLibraryConventions()
        target.requireExplicitApi()
        target.dependencies.add("api", target.project(":bindings"))
    }
}

private const val PLANS_FILE: String = "PLANS.md"
private const val FIXED_VERSION_CODE: Int = 1

public class AppPlugin : Plugin<Project> {
    override fun apply(target: Project) {
        target.applyLibraryConventions()
        target.dependencies.add("implementation", target.project(":infrastructure"))
    }
}

public class HubPlugin : Plugin<Project> {
    override fun apply(target: Project) {
        target.pluginManager.apply("com.android.application")
        val android: ApplicationExtension = target.extensions.getByType<ApplicationExtension>()
        target.applyAndroidConventions(android)
        android.defaultConfig.applicationId = "callback.${target.name}"
        android.defaultConfig.targetSdk = target.versionCatalog.intVersion("target-sdk")
        android.defaultConfig.ndk.abiFilters += ANDROID_ABIS
        android.buildTypes.getByName(RELEASE_BUILD_TYPE).signingConfig = android.signingConfigs.getByName("debug")
        val releaseVersion: Provider<String> =
            target.providers
                .fileContents(target.rootProject.layout.projectDirectory.file(PLANS_FILE))
                .asText
                .map { plans: String -> plans.lineSequence().first().substringBefore(":") }
        target.extensions.getByType<ApplicationAndroidComponentsExtension>().onVariants { variant: ApplicationVariant ->
            variant.outputs.forEach { output: VariantOutput ->
                output.versionName.set(releaseVersion)
                output.versionCode.set(FIXED_VERSION_CODE)
            }
            if (variant.buildType == RELEASE_BUILD_TYPE) {
                variant.packaging.jniLibs.excludes.add("lib/$EMULATOR_ABI/**")
            }
        }
        target.dependencies.add("implementation", target.project(":infrastructure"))
        target.appProjectPaths().forEach { path: String -> target.dependencies.add("implementation", target.project(path)) }
    }
}

private fun Project.applyLibraryConventions() {
    pluginManager.apply("com.android.library")
    applyAndroidConventions(extensions.getByType<LibraryExtension>())
}

private fun Project.appProjectPaths(): List<String> {
    val appsDirectory: File = rootDir.resolve("apps")
    return rootProject.childProjects.values
        .filter { project: Project -> project.projectDir.parentFile.parentFile == appsDirectory }
        .map { project: Project -> project.path }
        .sorted()
}
