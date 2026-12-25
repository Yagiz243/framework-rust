"""Un vrai Chrome s'abonne aux notifications, ferme Palabre, puis reçoit le message d'une amie."""
import json, sys, tempfile, time, urllib.request
from playwright.sync_api import sync_playwright

ICI = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:3002/"


def appel(chemin, corps):
    requete = urllib.request.Request(ICI + chemin, json.dumps(corps).encode(), {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(requete))


awa = appel("inscription", {"numero": "+243810000011", "nom": "Awa", "mot_de_passe": "motdepasse"})
with sync_playwright() as p:
    chrome = p.chromium.launch_persistent_context(tempfile.mkdtemp(), channel="chrome", headless=False, viewport={"width": 390, "height": 780})
    chrome.grant_permissions(["notifications"], origin=ICI.rstrip("/"))
    page = chrome.pages[0]
    page.on("console", lambda m: print("console :", m.text))
    page.goto(ICI)
    champs = page.locator(".field input")
    champs.nth(0).fill("+243810000012")
    champs.nth(1).fill("Ben")
    champs.nth(2).fill("motdepasse")
    page.click("text=\"M'inscrire\"")
    page.click('text="Activer"')
    # Un Chrome tout neuf met parfois longtemps à joindre les serveurs de Google.
    page.wait_for_selector('text="Ne rate aucun message"', state="detached", timeout=150000)
    page.screenshot(path="/tmp/push.png")
    page.goto("about:blank")  # Palabre est fermée
    time.sleep(1)
    amie = chrome.new_page()
    amie.goto(ICI + "sante")
    envoye = amie.evaluate(
        """async jeton => { const s = new WebSocket('/direct'.replace(/^/, location.origin.replace('http', 'ws')));
        await new Promise(r => s.onopen = r); s.send(JSON.stringify({Entrer: {jeton}}));
        await new Promise(r => s.onmessage = r);
        s.send(JSON.stringify({Envoyer: {a: '+243810000012', contenu: {Texte: 'Tu dors ? 😀'}}}));
        const e = await new Promise(r => s.onmessage = r); s.close(); return e.data }""",
        awa["jeton"],
    )
    print("message :", envoye)
    depart = time.time()
    for _ in range(150):
        recues = amie.evaluate(
            """async () => { const r = await navigator.serviceWorker.getRegistration('/');
            return r ? (await r.getNotifications()).map(n => [n.title, n.body]) : null }"""
        )
        if recues:
            break
        time.sleep(1)
    print("notifications :", recues, "après", round(time.time() - depart), "s")
    assert recues == [["Awa", "Tu dors ? 😀"]]
    print("Notification reçue avec Palabre fermée : réussi.")
