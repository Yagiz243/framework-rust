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


def toucher_loin(texte):
    for _ in range(6):
        for t, _, bornes in textes():
            if t and t.casefold() == texte.casefold():
                return toucher_bornes(bornes)
        adb("shell", "input", "swipe", "540", "1500", "540", "900", "300")
        time.sleep(1)
    capture("echec")
    raise SystemExit(f"« {texte} » introuvable en faisant défiler")


adb("install", "palabre.apk")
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
print("RESULTAT complet réussi")
