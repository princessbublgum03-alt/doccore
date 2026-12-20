package ru.doccore.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.File
import java.nio.ByteBuffer

/**
 * Рендерит страницы PDF в RGB8-массив через системный Android PdfRenderer,
 * заменяя тяжёлый libpdfium.so (экономия ~15-20 МБ в APK).
 */
class PdfPageRendererBridge(private val context: Context) {

    data class RgbPageFrame(
        val pageNumber: Int,
        val width: Int,
        val height: Int,
        val widthPoints: Float,
        val heightPoints: Float,
        val rgbBytes: ByteArray
    )

    fun renderPageRgb(pdfBytes: ByteArray, pageNumber1Indexed: Int, dpi: Int = 150, maxSidePx: Int = 2400): RgbPageFrame {
        val tempFile = File.createTempFile("doccore_render_", ".pdf", context.cacheDir)
        try {
            tempFile.writeBytes(pdfBytes)
            ParcelFileDescriptor.open(tempFile, ParcelFileDescriptor.MODE_READ_ONLY).use { pfd ->
                PdfRenderer(pfd).use { renderer ->
                    val index = (pageNumber1Indexed - 1).coerceIn(0, renderer.pageCount - 1)
                    renderer.openPage(index).use { page ->
                        val rawScale = dpi / 72f
                        val maxDim = maxOf(page.width, page.height).coerceAtLeast(1)
                        val safeScale = minOf(rawScale, maxSidePx.toFloat() / maxDim.toFloat())
                        val width = (page.width * safeScale).toInt().coerceAtLeast(1)
                        val height = (page.height * safeScale).toInt().coerceAtLeast(1)

                        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
                        Canvas(bitmap).drawColor(Color.WHITE)
                        page.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)

                        val rgba = ByteBuffer.allocate(width * height * 4)
                        bitmap.copyPixelsToBuffer(rgba)
                        val rgbaArr = rgba.array()

                        val rgb = ByteArray(width * height * 3)
                        var src = 0
                        var dst = 0
                        while (src < rgbaArr.size) {
                            rgb[dst++] = rgbaArr[src]
                            rgb[dst++] = rgbaArr[src + 1]
                            rgb[dst++] = rgbaArr[src + 2]
                            src += 4
                        }
                        bitmap.recycle()

                        return RgbPageFrame(
                            pageNumber = pageNumber1Indexed,
                            width = width,
                            height = height,
                            widthPoints = page.width.toFloat(),
                            heightPoints = page.height.toFloat(),
                            rgbBytes = rgb
                        )
                    }
                }
            }
        } finally {
            tempFile.delete()
        }
    }
}
