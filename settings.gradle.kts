pluginManagement {
    includeBuild("build-logic")
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "callback"

include(":bindings", ":infrastructure", ":hub")
project(":bindings").projectDir = file("hub/bindings")
project(":infrastructure").projectDir = file("infrastructure/android")
project(":hub").projectDir = file("hub/android")

val appDirectories: List<File> =
    file("apps").listFiles { dir: File -> dir.resolve("android").isDirectory }.orEmpty().sortedBy { it.name }
for (appDirectory: File in appDirectories) {
    include(":${appDirectory.name}")
    project(":${appDirectory.name}").projectDir = appDirectory.resolve("android")
}
