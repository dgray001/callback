plugins {
    `kotlin-dsl`
}

dependencies {
    compileOnly(libs.android.gradle)
    compileOnly(libs.kotlin.gradle)
    compileOnly(libs.ktlint.gradle)
}

gradlePlugin {
    plugins {
        register("callbackBindings") {
            id = "callback.bindings"
            implementationClass = "callback.buildlogic.BindingsPlugin"
        }
        register("callbackInfrastructure") {
            id = "callback.infrastructure"
            implementationClass = "callback.buildlogic.InfrastructurePlugin"
        }
        register("callbackApp") {
            id = "callback.app"
            implementationClass = "callback.buildlogic.AppPlugin"
        }
        register("callbackHub") {
            id = "callback.hub"
            implementationClass = "callback.buildlogic.HubPlugin"
        }
    }
}
