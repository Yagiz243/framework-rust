"""Imite un opérateur qui coupe les applications vers onrender.com, mais laisse passer le navigateur."""
import socket, struct, threading
S = socket.socket(); S.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); S.bind(("127.0.0.1", 8443)); S.listen()
def grease(b):
    i = 5 + 4 + 2 + 32; i += 1 + b[i]; c = b[i + 2:i + 4]
    return c[0] == c[1] and c[0] & 15 == 10
def pousser(a, b):
    try:
        while d := a.recv(65536): b.sendall(d)
    except OSError: pass
    for s in (a, b):
        try: s.shutdown(socket.SHUT_RDWR)
        except OSError: pass
def servir(c):
    ip, port = struct.unpack("!2xH4s8x", c.getsockopt(0, 80, 16))[::-1]
    b = c.recv(65536); navigateur = grease(b)
    print("CLIENT", "navigateur" if navigateur else "application", flush=True)
    if not navigateur:
        c.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack("ii", 1, 0)); c.close(); return
    d = socket.create_connection((socket.inet_ntoa(ip), port)); d.sendall(b)
    threading.Thread(target=pousser, args=(d, c), daemon=True).start(); pousser(c, d)
while 1: threading.Thread(target=servir, args=(S.accept()[0],), daemon=True).start()
