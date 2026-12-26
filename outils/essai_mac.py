"""Utilise les applications de Mac : un fichier dit à la page quoi faire, et on regarde ce qui est enregistré."""
import json, os, pathlib, subprocess, sys, time

SORTIE = pathlib.Path("target/p-rust")
CAPTURES = pathlib.Path("captures")
CAPTURES.mkdir(exist_ok=True)
GESTE = pathlib.Path(os.environ["P_RUST_ESSAI"])
DONNEES = pathlib.Path.home() / "Library/Application Support"


def capture(nom):
    time.sleep(1.5)
    subprocess.run(["screencapture", "-x", str(CAPTURES / f"{nom}.png")], check=False)


def faire(code):
    provisoire = GESTE.with_suffix(".tmp")
    provisoire.write_text(code)
    provisoire.rename(GESTE)
    for _ in range(40):
        time.sleep(0.5)
        if not GESTE.exists():
            time.sleep(1)
            return
    capture("echec")
    sys.exit("l'application ne répond pas")


def processus(paquet):
    return subprocess.run(["pgrep", "-x", paquet], capture_output=True, text=True).stdout.split()


def ouvrir(nom, paquet):
    subprocess.run(["open", "-n", str(SORTIE / f"{nom}.app")], check=True)
    for _ in range(30):
        time.sleep(1)
        if processus(paquet):
            time.sleep(5)
            assert processus(paquet), f"{nom} s'est fermée toute seule"
            return
    capture("echec")
    sys.exit(f"{nom} ne s'ouvre pas")


def quitter(nom, paquet):
    # Par le système, comme « Quitter » dans le menu.
    try:
        subprocess.run(["osascript", "-e", f'tell application "{nom}" to quit'], timeout=20)
    except subprocess.TimeoutExpired:
        print("osascript n'a pas répondu")
    for _ in range(10):
        time.sleep(1)
        if not processus(paquet):
            return
    print(f"{nom} : fermée de force")
    subprocess.run(["pkill", "-x", paquet])
    time.sleep(1)


def ajouter(titre):
    faire(
        "(()=>{const f=document.querySelector('.field input');f.value=" + json.dumps(titre) + ";"
        "f.dispatchEvent(new Event('input',{bubbles:true}));"
        "setTimeout(()=>[...document.querySelectorAll('button')].find(b=>(b.textContent+b.ariaLabel).includes('Ajouter')).click(),400)})()"
    )


etat = DONNEES / "framework.rust.taches/etat"
ouvrir("Mes tâches", "taches")
ajouter("Essayer sur un Mac")
capture("mac-1-taches")
assert "Essayer sur un Mac" in etat.read_text(), "la tâche n'est pas enregistrée"
quitter("Mes tâches", "taches")
ouvrir("Mes tâches", "taches")
ajouter("Deuxième ouverture")
capture("mac-2-taches-rouvertes")
garde = etat.read_text()
assert "Essayer sur un Mac" in garde and "Deuxième ouverture" in garde, "l'enregistrement est perdu"
print("Mes tâches : réussi, et l'enregistrement est gardé.")

# Le copier passe par le menu Édition. L'accès au clavier peut être refusé sur cette machine : on le dit, sans échouer.
faire("(()=>{const f=document.querySelector('.field input');f.value='copie de Mac';f.focus();f.select()})()")
try:
    touches = subprocess.run(["osascript", "-e", 'tell application "System Events" to keystroke "c" using command down'], timeout=20, capture_output=True, text=True)
    time.sleep(1)
    print("copier :", repr(subprocess.run(["pbpaste"], capture_output=True, text=True).stdout), touches.stderr.strip())
except subprocess.TimeoutExpired:
    print("copier : clavier refusé")
quitter("Mes tâches", "taches")

ouvrir("Vitrine", "vitrine")
capture("mac-3-vitrine")
faire("[...document.querySelectorAll('.chips button')].find(b=>b.textContent==='Vidéos').click()")
time.sleep(3)
capture("mac-4-videos")
faire("[...document.querySelectorAll('nav button')].find(b=>b.textContent.includes('Profil')).click()")
capture("mac-5-profil")
quitter("Vitrine", "vitrine")
print("Vitrine : réussi.")
