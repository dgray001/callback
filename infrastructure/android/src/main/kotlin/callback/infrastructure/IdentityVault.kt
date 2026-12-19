package callback.infrastructure

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.GCMParameterSpec

public enum class KeyStorage { STRONGBOX, TRUSTED_ENVIRONMENT, SOFTWARE, UNREPORTED }

public class IdentityVault(
    context: Context,
) {
    private val sealedFile: File = File(context.noBackupFilesDir, SEALED_FILE)

    public fun secretKey(): ByteArray = if (sealedFile.exists()) unseal(sealedFile.readBytes()) else createSecretKey()

    public fun keyStorage(): KeyStorage {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
            return KeyStorage.UNREPORTED
        }
        val key: SecretKey = wrappingKey()
        val info: KeyInfo = SecretKeyFactory.getInstance(key.algorithm, KEYSTORE).getKeySpec(key, KeyInfo::class.java) as KeyInfo
        return when (info.securityLevel) {
            KeyProperties.SECURITY_LEVEL_STRONGBOX -> KeyStorage.STRONGBOX
            KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT -> KeyStorage.TRUSTED_ENVIRONMENT
            KeyProperties.SECURITY_LEVEL_SOFTWARE -> KeyStorage.SOFTWARE
            else -> KeyStorage.UNREPORTED
        }
    }

    private fun createSecretKey(): ByteArray {
        val secret: ByteArray = ByteArray(SECRET_BYTES).also(SecureRandom()::nextBytes)
        val pending: File = File(sealedFile.path + PENDING_SUFFIX)
        pending.writeBytes(seal(secret))
        check(pending.renameTo(sealedFile)) { "could not store the sealed identity" }
        return secret
    }

    private fun seal(secret: ByteArray): ByteArray {
        val cipher: Cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, wrappingKey())
        return cipher.iv + cipher.doFinal(secret)
    }

    private fun unseal(sealed: ByteArray): ByteArray {
        val cipher: Cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.DECRYPT_MODE, wrappingKey(), GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES))
        return cipher.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES)
    }

    private fun wrappingKey(): SecretKey {
        val keyStore: KeyStore = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        return keyStore.getKey(KEY_ALIAS, null) as SecretKey? ?: generateWrappingKey()
    }

    private fun generateWrappingKey(): SecretKey {
        val purposes: Int = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        val specification: KeyGenParameterSpec =
            KeyGenParameterSpec
                .Builder(KEY_ALIAS, purposes)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(WRAPPING_KEY_BITS)
                .build()
        val generator: KeyGenerator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
        generator.init(specification)
        return generator.generateKey()
    }

    private companion object {
        const val KEYSTORE: String = "AndroidKeyStore"
        const val KEY_ALIAS: String = "callback-identity"
        const val SEALED_FILE: String = "identity.sealed"
        const val PENDING_SUFFIX: String = ".pending"
        const val TRANSFORMATION: String = "AES/GCM/NoPadding"
        const val SECRET_BYTES: Int = 32
        const val WRAPPING_KEY_BITS: Int = 256
        const val IV_BYTES: Int = 12
        const val TAG_BITS: Int = 128
    }
}
