package ru.doccore.app

import android.content.Context
import com.yandex.mobile.ads.common.MobileAds

/**
 * Обёртка под Рекламную сеть Яндекса (РСЯ).
 * Стратегия: бесплатный базовый функционал без спама,
 * мягкий баннер внизу и Rewarded Video только за доп. функции.
 */
object AdsManager {
    // Замени на реальные ID из кабинета РСЯ после публикации первой версии в RuStore.
    const val BANNER_AD_UNIT_ID = "demo-banner-yandex"
    const val REWARDED_AD_UNIT_ID = "demo-rewarded-yandex"

    fun initialize(context: Context) {
        MobileAds.initialize(context) {
            // SDK готов к показу рекламы.
        }
    }
}
