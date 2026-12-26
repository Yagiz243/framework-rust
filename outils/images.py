"""Sert un dossier, morceau par morceau si on le demande : l'iPhone l'exige pour les vidéos.
python3 outils/images.py 3088 exemples/vitrine/images"""
import http.server, os, re, sys


class Serveur(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        demande = re.fullmatch(r"bytes=(\d+)-(\d*)", self.headers.get("Range", ""))
        chemin = self.translate_path(self.path)
        if not demande or not os.path.isfile(chemin):
            return super().do_GET()
        taille = os.path.getsize(chemin)
        debut = int(demande[1])
        fin = min(int(demande[2] or taille - 1), taille - 1)
        if debut > fin:
            return self.send_error(416)
        self.send_response(206)
        self.send_header("Content-Type", self.guess_type(chemin))
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Range", f"bytes {debut}-{fin}/{taille}")
        self.send_header("Content-Length", str(fin - debut + 1))
        self.end_headers()
        with open(chemin, "rb") as fichier:
            fichier.seek(debut)
            self.wfile.write(fichier.read(fin - debut + 1))


http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), lambda *a: Serveur(*a, directory=sys.argv[2])).serve_forever()
