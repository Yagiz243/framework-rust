"""Ben, un ami automatique : il répond à chaque message reçu dans la discussion."""
import asyncio, json, time, urllib.error, urllib.request
import websockets

NUMERO = "+243998765432"
COMPTE = json.dumps({"numero": NUMERO, "nom": "Ben", "mot_de_passe": "motdepasse"}).encode()


def appel(chemin):
    requete = urllib.request.Request("http://127.0.0.1:3002" + chemin, COMPTE, {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(requete))


async def ecouter(session):
    async with websockets.connect("ws://127.0.0.1:3002/direct") as lien:
        await lien.send(json.dumps({"Entrer": {"jeton": session["jeton"]}}))
        print(time.strftime("%X"), "Ben est en ligne", flush=True)
        async for texte in lien:
            message = json.loads(texte)
            if isinstance(message, dict) and message.get("Message", {}).get("message", {}).get("a") == NUMERO:
                recu = message["Message"]["message"]
                await lien.send(json.dumps({"Lu": {"de": recu["de"]}}))
                texte = recu["contenu"].get("Texte", "un fichier")
                await asyncio.sleep(1)
                await lien.send(json.dumps({"Envoyer": {"a": recu["de"], "contenu": {"Texte": "Bien reçu : " + texte}}}))


async def main():
    try:
        session = appel("/inscription")
    except urllib.error.HTTPError:
        session = appel("/connexion")
    while True:
        try:
            await ecouter(session)
            print(time.strftime("%X"), "connexion fermée", flush=True)
        except (OSError, websockets.WebSocketException) as e:
            print(time.strftime("%X"), "connexion perdue :", repr(e), flush=True)
        await asyncio.sleep(1)


asyncio.run(main())
