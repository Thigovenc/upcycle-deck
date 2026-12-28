package io.github.thigovenc.upcycledeck

import com.google.zxing.BarcodeFormat
import com.google.zxing.qrcode.QRCodeWriter
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class QrDecoderTest {
    private val text = "upcycledeck://pair?address=192.168.0.10:8765&code=ABCD2345&cert=" + "AB12".repeat(16)

    /** A camera frame in NV21: brightness first, then color, which the decoder must ignore. */
    private fun frame(dark: Int, light: Int): ByteArray {
        val code = QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 400, 400)
        val frame = ByteArray(640 * 480 * 3 / 2) { light.toByte() }
        for (y in 0 until 400) for (x in 0 until 400) {
            if (code.get(x, y)) frame[(y + 40) * 640 + x + 120] = dark.toByte()
        }
        return frame
    }

    @Test
    fun readsNormalAndInvertedCodes() {
        assertEquals(text, QrDecoder.decode(frame(dark = 20, light = 230), 640, 480))
        assertEquals(text, QrDecoder.decode(frame(dark = 230, light = 20), 640, 480))
    }

    @Test
    fun findsNothingInAnEmptyFrame() {
        assertNull(QrDecoder.decode(ByteArray(640 * 480 * 3 / 2), 640, 480))
    }
}
