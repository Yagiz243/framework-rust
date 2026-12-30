package prust

import android.content.Context
import com.google.firebase.messaging.FirebaseMessaging

/** Les notifications envoyées par un serveur, avec Firebase. Quand l'application est fermée, Firebase les montre lui-même. */
object Push {
    /** Le jeton de ce téléphone, ou null s'il est introuvable. */
    fun token(context: Context, answer: (String?) -> Unit) {
        // Le canal que le serveur nomme doit exister avant la première notification.
        channel(context)
        Call.channel(context)
        FirebaseMessaging.getInstance().token.addOnCompleteListener { task ->
            if (!task.isSuccessful) android.util.Log.w("PRust", "push", task.exception)
            answer(if (task.isSuccessful) task.result else null)
        }
    }
}
