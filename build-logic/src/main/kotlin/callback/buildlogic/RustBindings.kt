package callback.buildlogic

import com.android.build.api.variant.LibraryAndroidComponentsExtension
import com.android.build.api.variant.LibraryVariant
import org.gradle.api.DefaultTask
import org.gradle.api.Project
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFile
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.api.tasks.TaskProvider
import org.gradle.kotlin.dsl.getByType
import org.gradle.kotlin.dsl.register
import org.gradle.kotlin.dsl.withType
import org.gradle.process.ExecOperations
import java.io.File
import javax.inject.Inject

public const val PHONE_ABI: String = "arm64-v8a"
public const val EMULATOR_ABI: String = "x86_64"
public val ANDROID_ABIS: List<String> = listOf(PHONE_ABI, EMULATOR_ABI)
public const val RELEASE_BUILD_TYPE: String = "release"
private const val HUB_CRATE: String = "callback-hub"

public abstract class CargoTask : DefaultTask() {
    @get:Internal public abstract val workspaceDirectory: DirectoryProperty

    @get:Inject protected abstract val execOperations: ExecOperations

    protected fun cargo(
        arguments: List<String>,
        extraEnvironment: Map<String, String> = emptyMap(),
    ) {
        execOperations.exec {
            workingDir = workspaceDirectory.get().asFile
            environment(extraEnvironment)
            commandLine(listOf("cargo") + arguments)
        }
    }
}

public abstract class CargoNdkBuild : CargoTask() {
    @get:Input public abstract val crateName: Property<String>

    @get:Input public abstract val profile: Property<String>

    @get:Input public abstract val abis: ListProperty<String>

    @get:Internal public abstract val ndkDirectory: DirectoryProperty

    @get:Internal public abstract val cargoToolsDirectory: DirectoryProperty

    @get:OutputDirectory public abstract val jniLibsDirectory: DirectoryProperty

    @TaskAction
    public fun build() {
        val targetArguments: List<String> = abis.get().flatMap { abi: String -> listOf("-t", abi) }
        val outputArguments: List<String> = listOf("-o", jniLibsDirectory.get().asFile.path)
        val environment: Map<String, String> =
            mapOf(
                "ANDROID_NDK_HOME" to ndkDirectory.get().asFile.path,
                "PATH" to cargoToolsDirectory.get().asFile.path + File.pathSeparator + System.getenv("PATH"),
            )
        cargo(listOf("ndk") + targetArguments + outputArguments + listOf("build", "--profile", profile.get(), "-p", crateName.get()), environment)
        val libraryFileName: String = libraryFileName(crateName.get())
        jniLibsDirectory.get().asFileTree
            .filter { library: File -> library.name != libraryFileName }
            .forEach { dependencyLibrary: File -> dependencyLibrary.delete() }
    }
}

public abstract class UniffiBindgen : CargoTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    public abstract val nativeLibrary: RegularFileProperty

    @get:OutputDirectory public abstract val kotlinDirectory: DirectoryProperty

    @TaskAction
    public fun generate() {
        kotlinDirectory.get().asFile.deleteRecursively()
        cargo(
            listOf("run", "-q", "-p", "uniffi-bindgen", "--", "generate", "--no-format") +
                listOf("--library", nativeLibrary.get().asFile.path) +
                listOf("--language", "kotlin", "--out-dir", kotlinDirectory.get().asFile.path),
        )
    }
}

internal fun Project.registerRustBindings() {
    val libraryFileName: String = libraryFileName(HUB_CRATE)
    tasks.withType<CargoTask>().configureEach { workspaceDirectory.set(rootProject.layout.projectDirectory) }
    val androidComponents: LibraryAndroidComponentsExtension = extensions.getByType<LibraryAndroidComponentsExtension>()
    androidComponents.onVariants { variant: LibraryVariant ->
        val variantName: String = variant.name.replaceFirstChar(Char::uppercaseChar)
        val outputDirectory: String = "generated/rust/${variant.name}"
        val cargoNdkBuild: TaskProvider<CargoNdkBuild> =
            tasks.register<CargoNdkBuild>("cargoNdkBuild$variantName") {
                crateName.set(HUB_CRATE)
                val release: Boolean = variant.buildType == RELEASE_BUILD_TYPE
                profile.set(if (release) RELEASE_BUILD_TYPE else "android-debug")
                abis.set(if (release) listOf(PHONE_ABI) else ANDROID_ABIS)
                jniLibsDirectory.set(layout.buildDirectory.dir("$outputDirectory/jniLibs"))
                ndkDirectory.set(androidComponents.sdkComponents.ndkDirectory)
                cargoToolsDirectory.set(rootProject.layout.projectDirectory.dir(".toolchain/cargo/bin"))
                outputs.upToDateWhen { false }
            }
        val uniffiBindgen: TaskProvider<UniffiBindgen> =
            tasks.register<UniffiBindgen>("uniffiBindgen$variantName") {
                nativeLibrary.set(cargoNdkBuild.flatMap { it.jniLibsDirectory.file("$PHONE_ABI/$libraryFileName") })
                kotlinDirectory.set(layout.buildDirectory.dir("$outputDirectory/kotlin"))
            }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdkBuild, CargoNdkBuild::jniLibsDirectory)
        variant.sources.kotlin?.addGeneratedSourceDirectory(uniffiBindgen, UniffiBindgen::kotlinDirectory)
    }
}

private fun libraryFileName(crateName: String): String = "lib${crateName.replace('-', '_')}.so"
