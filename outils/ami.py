"""Ben, un ami automatique : il répond à chaque message reçu dans la discussion."""
import asyncio, json, urllib.error, urllib.request
import websockets

COMPTE = json.dumps({"nom": "Ben", "mot_de_passe": "motdepasse"}).encode()


def appel(chemin):
    requete = urllib.request.Request("http://127.0.0.1:3002" + chemin, COMPTE, {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(requete))


async def main():
    try:
        session = appel("/inscription")
    except urllib.error.HTTPError:
        session = appel("/connexion")
    async with websockets.connect("ws://127.0.0.1:3002/direct") as lien:
        await lien.send(json.dumps({"Entrer": {"jeton": session["jeton"]}}))
        print("Ben est en ligne", flush=True)
        async for texte in lien:
            message = json.loads(texte)
            if isinstance(message, dict) and message.get("Message", {}).get("a") == "Ben":
                recu = message["Message"]
                await asyncio.sleep(1)
                await lien.send(json.dumps({"Envoyer": {"a": recu["de"], "texte": "Bien reçu : " + recu["texte"]}}))


asyncio.run(main())
