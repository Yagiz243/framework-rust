package prust

import android.content.Context
import androidx.media3.common.util.UnstableApi
import androidx.media3.database.StandaloneDatabaseProvider
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.cache.CacheDataSource
import androidx.media3.datasource.cache.LeastRecentlyUsedCacheEvictor
import androidx.media3.datasource.cache.SimpleCache
import androidx.media3.datasource.okhttp.OkHttpDataSource
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** D'où viennent les vidéos qui se lancent toutes seules. */
@androidx.annotation.OptIn(UnstableApi::class)
object Films {
    private const val LIMIT = 20_000_000L
    private var kept: SimpleCache? = null

    /** Un seul par dossier, pour toute l'application. */
    private fun cache(context: Context): SimpleCache = kept ?: SimpleCache(
        File(context.cacheDir, "films"), LeastRecentlyUsedCacheEvictor(LIMIT), StandaloneDatabaseProvider(context.applicationContext),
    ).also { kept = it }

    /** Le lien lui-même, sauf pour le moteur du navigateur : lui rapporte d'abord le fichier. */
    suspend fun path(context: Context, src: String): String =
        if (remote(src) && withContext(Dispatchers.IO) { Network.path(src) } != Network.BROWSER) src else playable(context, src)

    fun source(context: Context, path: String): DataSource.Factory {
        if (!remote(path)) return DefaultDataSource.Factory(context)
        return CacheDataSource.Factory().setCache(cache(context))
            .setUpstreamDataSourceFactory(OkHttpDataSource.Factory(Network.client(Network.path(path))))
            .setFlags(CacheDataSource.FLAG_IGNORE_CACHE_ON_ERROR)
    }
}
