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


def ecrire(rang, texte):
    champs = [b for _, c, b in textes() if c == "android.widget.EditText"]
    toucher_bornes(champs[rang])
    adb("shell", "input", "text", texte)
    adb("shell", "input", "keyevent", "KEYCODE_BACK")
    time.sleep(1)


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
lancer("discussion")
attendre("Créer mon compte")
time.sleep(2)
ecrire(0, "0800000000")
ecrire(1, "Essai")
adb("shell", "input", "swipe", "540", "1500", "540", "600", "300")
time.sleep(1)
# Trop court : le serveur refuse, aucun compte n'est créé.
ecrire(-1, "abc")
toucher_loin("M'inscrire")
for i in range(40):
    vus = [t for t, _, _ in textes() if t]
    if any("8 caractères" in t or "injoignable" in t for t in vus):
        break
    time.sleep(2)
print("RESULTAT", vus)
pathlib.Path("diag.png").write_bytes(adb("exec-out", "screencap", "-p"))
