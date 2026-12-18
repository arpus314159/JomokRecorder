package org.lineageos.recorder

import java.nio.ByteBuffer
import java.nio.ByteOrder

object RustCore {
    val isLoaded: Boolean = try {
        System.loadLibrary("rust_core")
        true
    } catch (_: Throwable) {
        false
    }

    @JvmStatic
    external fun buildWavHeader(sampleRate: Int, channels: Int): ByteArray?

    @JvmStatic
    external fun normalizeAmplitude(
        rawAmplitude: Int,
        maxAudioValue: Float,
        idleAmplitude: Float,
    ): Float

    fun safeBuildWavHeader(sampleRate: Int, channels: Int): ByteArray {
        if (isLoaded) {
            try {
                val res = buildWavHeader(sampleRate, channels)
                if (res != null && res.size == 44 && res[0] == 'R'.code.toByte()) {
                    return res
                }
            } catch (_: Throwable) {
            }
        }
        return fallbackBuildWavHeader(sampleRate, channels)
    }

    fun safeNormalizeAmplitude(
        rawAmplitude: Int,
        maxAudioValue: Float,
        idleAmplitude: Float,
    ): Float {
        if (isLoaded) {
            try {
                return normalizeAmplitude(rawAmplitude, maxAudioValue, idleAmplitude)
            } catch (_: Throwable) {
            }
        }
        val denom = if (maxAudioValue <= 0f) 1f else maxAudioValue
        return (rawAmplitude.coerceAtLeast(0) / denom).coerceAtMost(idleAmplitude)
    }

    private fun fallbackBuildWavHeader(sampleRate: Int, channels: Int): ByteArray {
        val header = ByteBuffer.allocate(44).order(ByteOrder.LITTLE_ENDIAN)
        header.put("RIFF".toByteArray())
        header.putInt(0)
        header.put("WAVE".toByteArray())
        header.put("fmt ".toByteArray())
        header.putInt(16)
        header.putShort(1)
        header.putShort(channels.toShort())
        header.putInt(sampleRate)
        header.putInt(sampleRate * channels * 2)
        header.putShort((channels * 2).toShort())
        header.putShort(16)
        header.put("data".toByteArray())
        header.putInt(0)
        return header.array()
    }
}
