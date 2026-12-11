"""Verificare independentă a codificatorului QR din pagină: matricele scrise de qr-check.mjs trebuie să fie,
modul cu modul, cele produse de biblioteca Python `qrcode` pentru același text, versiune și nivel L
(cu una dintre cele opt măști). Cere: pip install qrcode."""
import json, sys
import qrcode

cases = json.load(open(sys.argv[1] if len(sys.argv) > 1 else "/tmp/qr-cases.json"))
bad = []
for v, c in enumerate(cases, 1):
    mine = [[ch == "1" for ch in row] for row in c["rows"]]
    same = False
    for mask in range(8):
        q = qrcode.QRCode(version=v, error_correction=qrcode.constants.ERROR_CORRECT_L, border=0, mask_pattern=mask)
        q.add_data(c["text"].encode())
        q.make(fit=False)
        same = same or q.get_matrix() == mine
    if not same:
        bad.append(v)
print(f"identice cu referința: {len(cases) - len(bad)}/{len(cases)}" + (f"; diferite: versiunile {bad}" if bad else ""))
sys.exit(1 if bad else 0)
