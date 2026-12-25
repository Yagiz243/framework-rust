"""Installe les applications dans l'émulateur, les utilise et prend des captures."""
import pathlib, re, subprocess, time
import xml.etree.ElementTree as ET

SORTIE = pathlib.Path("captures")
SORTIE.mkdir(exist_ok=True)


def adb(*args, **kw):
    return subprocess.run(["adb", *args], check=True, capture_output=True, timeout=180, **kw).stdout


def textes():
    for _ in range(5):
        try:
            adb("shell", "uiautomator", "dump", "/sdcard/ui.xml")
            racine = ET.fromstring(adb("exec-out", "cat", "/sdcard/ui.xml"))
            return [(n.get("text") or n.get("content-desc"), n.get("class"), n.get("bounds")) for n in racine.iter("node")]
        except (subprocess.CalledProcessError, ET.ParseError):
            time.sleep(2)
    raise SystemExit("Impossible de lire l'écran")


def attendre(texte):
    for _ in range(15):
        vus = textes()
        for t, _, bornes in vus:
            if t and t.casefold() == texte.casefold():
                return bornes
        time.sleep(1)
    capture("echec")
    raise SystemExit(f"« {texte} » introuvable. À l'écran : {[t for t, _, _ in vus if t]}")


def attendre_debut(debut):
    for _ in range(15):
        for t, _, bornes in textes():
            if t and t.startswith(debut):
                return bornes
        time.sleep(1)
    capture("echec")
    raise SystemExit(f"Rien ne commence par « {debut} »")


def toucher_bornes(bornes):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", bornes))
    adb("shell", "input", "tap", str((x1 + x2) // 2), str((y1 + y2) // 2))
    time.sleep(1)


def toucher(texte):
    toucher_bornes(attendre(texte))


def capture(nom):
    (SORTIE / f"{nom}.png").write_bytes(adb("exec-out", "screencap", "-p"))


def lancer(app):
    adb("shell", "am", "start", "-W", "-n", f"framework.rust.{app}/prust.MainActivity")


for app in ("compteur", "taches", "boutique", "carnet", "telephone", "formulaire", "discussion"):
    adb("install", "-r", f"target/p-rust/{app}.apk")

def toucher_loin(texte):
    for _ in range(6):
        for t, _, bornes in textes():
            if t and t.casefold() == texte.casefold():
                return toucher_bornes(bornes)
        adb("shell", "input", "swipe", "540", "1500", "540", "900", "300")
        time.sleep(1)
    capture("echec")
    raise SystemExit(f"« {texte} » introuvable en faisant défiler")


# Palabre : Ben est un ami automatique (outils/ami.py).
def ecrire(rang, texte):
    champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
    toucher_bornes(champs[rang])
    adb("shell", "input", "text", texte)
    adb("shell", "input", "keyevent", "KEYCODE_BACK")
    time.sleep(1)


lancer("discussion")
attendre("Créer mon compte")
time.sleep(1)
capture("23-inscription")
ecrire(0, "0812345678")
ecrire(1, "Awa")
adb("shell", "input", "swipe", "540", "1500", "540", "600", "300")
time.sleep(1)
ecrire(-1, "motdepasse")
toucher_loin("M'inscrire")
attendre("Awa, en ligne")
toucher("Ajouter un numéro")
time.sleep(1)
ecrire(0, "0998765432")
toucher("Chercher")
toucher("Écrire à Ben")
attendre("Dis bonjour à Ben !")
toucher_bornes(next(b for _, c, b in textes() if c == "android.widget.EditText"))
adb("shell", "input", "text", "Salut%sBen")
toucher("Envoyer")
attendre("Bien reçu : Salut Ben")
attendre("Message")  # le champ reste visible au-dessus du clavier
adb("shell", "input", "keyevent", "KEYCODE_BACK")
time.sleep(1)
toucher("Enregistrer un message vocal")
toucher("While using the app")
time.sleep(3)
toucher("Envoyer le message vocal")
toucher("Écouter")
attendre("Bien reçu : un fichier")
capture("24-vocal")
toucher("Joindre un fichier")
toucher("Position")
toucher("While using the app")
for _ in range(20):
    adb("emu", "geo", "fix", "15.322", "-4.325")
    time.sleep(1)
    if any(t == "Ouvrir la carte" for t, _, _ in textes()):
        break
attendre("Ouvrir la carte")
time.sleep(10)
capture("25-carte")
toucher("Retour")
time.sleep(1)
capture("26-discussions")
print("Palabre : réussi.")


# Le formulaire : listes, date, heure, curseur, cases.
lancer("formulaire")
toucher("Départ")
toucher("Kinshasa")
toucher("Arrivée")
capture("27-liste")
toucher("Matadi")
toucher("Jour du départ")
time.sleep(1)
capture("28-date")
toucher("OK")
toucher("Heure du départ")
time.sleep(1)
capture("29-heure")
toucher("OK")
bornes = next(b for t, c, b in textes() if c and c.endswith("SeekBar"))
x1, y1, x2, y2 = map(int, re.findall(r"\d+", bornes))
adb("shell", "input", "tap", str((x1 + x2) // 2), str((y1 + y2) // 2))
attendre("20 kg")
toucher_loin("Aller-retour")
attendre("Jour du retour")
toucher_loin("J'accepte les conditions du voyage")
capture("30-formulaire")
toucher_loin("Aller-retour")
toucher("Préparer ma demande")
attendre("Demande prête")
time.sleep(1)
capture("31-demande")
print("Formulaire : réussi.")

lancer("compteur")
toucher("Ajouter")
toucher("Ajouter")
attendre("2")
capture("1-compteur")

lancer("taches")
attendre("Mes tâches")
champ = next(b for _, c, b in textes() if c == "android.widget.EditText")
toucher_bornes(champ)
adb("shell", "input", "text", "Acheter%sdu%spain")
adb("shell", "input", "keyevent", "KEYCODE_ENTER")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
attendre("Acheter du pain")
capture("2-taches")
toucher("Acheter du pain")
attendre("Détail")
capture("3-detail")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
toucher("Apparence")
toucher("Océan")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
attendre("Mes tâches")
time.sleep(1)
adb("shell", "am", "force-stop", "framework.rust.taches")
lancer("taches")
attendre("Acheter du pain")
capture("4-apres-redemarrage")
lancer("boutique")
attendre("Se connecter")
time.sleep(1)
capture("5-connexion")
champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
toucher_bornes(champs[0])
adb("shell", "input", "text", "Awa%sMbala")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
time.sleep(1)
champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
toucher_bornes(champs[1])
adb("shell", "input", "text", "demo1234")
adb("shell", "input", "keyevent", "KEYCODE_ENTER")
attendre("Bonjour, Awa Mbala")
time.sleep(1)
capture("6-accueil")
toucher("Mangue")
toucher("Plus")
toucher("Ajouter aux favoris")
capture("7-produit")
toucher_bornes(attendre_debut("Ajouter 3"))
toucher("Retour")
toucher("Catalogue")
attendre("Rechercher un produit")
time.sleep(1)
capture("8-catalogue")
toucher("Panier")
attendre("Commander")
time.sleep(1)
capture("9-panier")
toucher("Commander")
attendre("Merci pour ta commande")
time.sleep(1)
capture("10-confirmation")
toucher("Voir mes commandes")
attendre("Commande n° 1")
toucher("Retour")
toucher("Profil")
attendre("Mes favoris")
time.sleep(1)
capture("11-profil")
adb("shell", "cmd", "uimode", "night", "yes")
time.sleep(2)
toucher("Accueil")
time.sleep(1)
capture("12-mode-sombre")
toucher("Profil")
toucher("Se déconnecter")
attendre("Se connecter")

# Le carnet parle au vrai serveur, qui tourne sur la machine à côté.
adb("shell", "cmd", "uimode", "night", "no")
time.sleep(2)
lancer("carnet")
attendre("Créer un compte")
champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
toucher_bornes(champs[0])
adb("shell", "input", "text", "Awa")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
time.sleep(1)
champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
toucher_bornes(champs[1])
adb("shell", "input", "text", "motdepasse")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
toucher("Créer un compte")
attendre("Aucune note pour le moment.")
toucher_bornes(next(b for _, c, b in textes() if c == "android.widget.EditText"))
adb("shell", "input", "text", "Appeler%sBen")
adb("shell", "input", "keyevent", "KEYCODE_ENTER")
adb("shell", "input", "keyevent", "KEYCODE_BACK")
attendre("Supprimer")
adb("shell", "am", "force-stop", "framework.rust.carnet")
lancer("carnet")
attendre("Appeler Ben")
time.sleep(1)
capture("13-carnet")

# Les fonctions du téléphone.
def notification(texte, attente):
    for _ in range(attente):
        if texte in adb("shell", "dumpsys", "notification", "--noredact").decode(errors="replace"):
            return
        time.sleep(1)
    capture("echec")
    raise SystemExit(f"notification « {texte} » absente")


adb("push", "photo.jpg", "/sdcard/Pictures/photo.jpg")
adb("shell", "content", "call", "--uri", "content://media", "--method", "scan_volume", "--arg", "external_primary")
time.sleep(3)
lancer("telephone")
toucher("Choisir")
time.sleep(3)
capture("14-choix-photo")
toucher_bornes(attendre_debut("Photo taken"))
attendre("Photo")
time.sleep(1)
capture("15-photo")
toucher("Supprimer")
attendre("Supprimer la photo ?")
capture("16-question")
toucher("Garder")
toucher_loin("Maintenant")
toucher("Allow")
notification("Elle vient de partir.", 15)
capture("17-notification")
toucher_loin("Dans 10 s")
toucher_loin("Où suis-je ?")
toucher("While using the app")
for _ in range(20):
    adb("emu", "geo", "fix", "15.322", "-4.325")
    time.sleep(1)
    if any(t and t.startswith("-4.32") for t, _, _ in textes()):
        break
attendre_debut("-4.32")
capture("18-position")
adb("shell", "input", "keyevent", "KEYCODE_HOME")
notification("Elle était prévue.", 120)
print("Photo, notifications et position : réussi.")

subprocess.run(["p-rust", "run", "android"], cwd="envoi-photo", check=True, timeout=900)
toucher("Envoyer une photo")
time.sleep(3)
toucher_bornes(attendre_debut("Photo taken"))
attendre("Reçu : image/jpeg 640x1280")
print("Envoi de photo : réussi.")

# L'appareil photo dépend de l'application installée dans l'émulateur : on regarde, sans bloquer.
try:
    lancer("telephone")
    adb("shell", "input", "swipe", "540", "700", "540", "1900", "200")
    adb("shell", "input", "swipe", "540", "700", "540", "1900", "200")
    avant = sum(t == "Photo" for t, _, _ in textes())
    toucher("Prendre")
    time.sleep(6)
    for t, _, bornes in textes():
        if t and t.casefold() in ("next", "while using the app", "allow"):
            toucher_bornes(bornes)
            time.sleep(2)
    toucher("Shutter")
    time.sleep(4)
    capture("19-appareil-photo")
    toucher("Done")
    time.sleep(4)
    apres = sum(t == "Photo" for t, _, _ in textes())
    print("Appareil photo :", "réussi" if apres > avant else f"pas de nouvelle photo ({avant}, {apres})")
except (SystemExit, subprocess.SubprocessError) as e:
    print("Appareil photo : non vérifié,", e)
adb("shell", "input", "keyevent", "KEYCODE_HOME")

# Une application toute neuve, créée puis installée avec l'outil.
subprocess.run(["p-rust", "run", "android"], cwd="premiere-app", check=True, timeout=900)
attendre("Bonjour !")
time.sleep(1)
capture("20-nouvelle-app")
print("Essai réussi : la tâche est toujours là après un redémarrage.")
