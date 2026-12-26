"""Utilise les .exe comme une personne : la fenêtre est pilotée par le port de contrôle de WebView2."""
import pathlib, subprocess, sys, time
from playwright.sync_api import sync_playwright

SORTIE = pathlib.Path("target/p-rust")
CAPTURES = pathlib.Path("captures")
CAPTURES.mkdir(exist_ok=True)
# Seulement sur cette machine d'essai : ouvre le port de contrôle.
cle = r"HKCU\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments"
subprocess.run(["reg", "add", cle, "/v", "*", "/d", "--remote-debugging-port=9222", "/f"], check=True)


def ecran(nom):
    # Tout l'écran, avec le cadre de la fenêtre.
    from PIL import ImageGrab
    time.sleep(1)
    ImageGrab.grab().save(CAPTURES / f"{nom}.png")


class Fenetre:
    def __init__(self, p, nom):
        self.programme = subprocess.Popen([str(SORTIE / f"{nom}.exe")])
        for essai in range(40):
            time.sleep(1)
            if self.programme.poll() is not None:
                sys.exit(f"{nom} s'est fermé : {self.programme.returncode}")
            try:
                self.navigateur = p.chromium.connect_over_cdp("http://127.0.0.1:9222")
                self.page = self.navigateur.contexts[0].pages[0]
                break
            except Exception as erreur:
                if essai == 39:
                    ecran("echec")
                    raise erreur
        self.page.on("console", lambda m: print("console :", m.text))
        self.page.wait_for_selector(".screen", timeout=20000)

    def fermer(self):
        subprocess.run(["taskkill", "/IM", pathlib.Path(self.programme.args[0]).name], check=True)
        print("fermé :", self.programme.wait(20))
        time.sleep(2)


with sync_playwright() as p:
    f = Fenetre(p, "Voyage")
    g = f.page
    print("adresse :", g.url)
    g.get_by_label("Départ", exact=True).select_option("Kinshasa")
    g.get_by_label("Arrivée").select_option("Matadi")
    g.get_by_label("Bagages").fill("25")
    ecran("windows-1-voyage")
    f.fermer()
    f = Fenetre(p, "Voyage")
    assert f.page.get_by_text("25 kg").is_visible(), "l'enregistrement est perdu"
    f.fermer()
    print("Voyage : réussi, et l'enregistrement est gardé.")

    f = Fenetre(p, "Wenze")
    i = f.page.locator(".field input")
    i.nth(0).fill("Awa")
    i.nth(1).fill("essai1234")
    i.nth(1).press("Enter")
    f.page.wait_for_selector("nav button")
    ecran("windows-2-wenze")
    f.fermer()
    print("Wenze : réussi.")

    f = Fenetre(p, "Palabre")
    i = f.page.locator(".field input")
    i.nth(0).fill("0812345678")
    i.nth(1).type("Awa", delay=20)
    i.nth(2).type("motdepasse", delay=20)
    i.nth(2).press("Enter")
    f.page.wait_for_selector("text=en ligne", timeout=30000)
    ecran("windows-3-palabre")
    f.fermer()
    print("Palabre : réussi, avec Internet et le temps réel.")
