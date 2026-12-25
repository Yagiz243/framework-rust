"""Reçoit une photo et répond avec son genre et ses dimensions."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import struct


def taille(jpeg):
    i = 2
    while i < len(jpeg):
        marque, longueur = jpeg[i + 1], struct.unpack(">H", jpeg[i + 2:i + 4])[0]
        if marque in (0xC0, 0xC2):
            hauteur, largeur = struct.unpack(">HH", jpeg[i + 5:i + 9])
            return f"{largeur}x{hauteur}"
        i += 2 + longueur
    return "illisible"


class Serveur(BaseHTTPRequestHandler):
    def repondre(self, texte):
        self.send_response(200)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "*")
        self.end_headers()
        self.wfile.write(texte.encode())

    def do_OPTIONS(self):
        self.repondre("")

    def do_POST(self):
        corps = self.rfile.read(int(self.headers["Content-Length"]))
        self.repondre(f"Reçu : {self.headers['Content-Type']} {taille(corps)}")


HTTPServer(("127.0.0.1", 3001), Serveur).serve_forever()
