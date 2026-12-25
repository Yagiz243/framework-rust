"""Ben, un ami automatique : il répond à chaque message reçu dans la discussion."""
import asyncio, json, time, urllib.error, urllib.request
import websockets

COMPTE = json.dumps({"nom": "Ben", "mot_de_passe": "motdepasse"}).encode()


def appel(chemin):
    requete = urllib.request.Request("http://127.0.0.1:3002" + chemin, COMPTE, {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(requete))


async def ecouter(session):
    async with websockets.connect("ws://127.0.0.1:3002/direct") as lien:
        await lien.send(json.dumps({"Entrer": {"jeton": session["jeton"]}}))
        print(time.strftime("%X"), "Ben est en ligne", flush=True)
        async for texte in lien:
            message = json.loads(texte)
            if isinstance(message, dict) and message.get("Message", {}).get("a") == "Ben":
                recu = message["Message"]
                await asyncio.sleep(1)
                await lien.send(json.dumps({"Envoyer": {"a": recu["de"], "texte": "Bien reçu : " + recu["texte"]}}))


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
