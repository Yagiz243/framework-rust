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
            if t == texte:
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


for app in ("compteur", "taches", "boutique", "carnet"):
    adb("install", "-r", f"target/p-rust/{app}.apk")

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

# Une application toute neuve, créée puis installée avec l'outil.
subprocess.run(["p-rust", "run", "android"], cwd="premiere-app", check=True, timeout=900)
attendre("Bonjour !")
time.sleep(1)
capture("14-nouvelle-app")
print("Essai réussi : la tâche est toujours là après un redémarrage.")
