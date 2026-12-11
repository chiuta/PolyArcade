"""Capturile de ecran ale paginii de prezentare, făcute din aplicația reală (dist/index.html) cu Playwright.
Rulare: bash tools/build-web.sh && python3 tools/site-shots.py   (cere playwright și Pillow)."""
import asyncio, functools, http.server, io, pathlib, threading
from PIL import Image
from playwright.async_api import async_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "web" / "site" / "img"
ARGS = ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"]

def serve():
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(ROOT / "dist"))
    handler.log_message = lambda *a: None
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv

async def shot(pg, name, clip=None, selector=None):
    png = await (pg.locator(selector).screenshot() if selector else pg.screenshot(clip=clip))
    Image.open(io.BytesIO(png)).convert("RGB").save(OUT / f"{name}.webp", "WEBP", quality=82)
    print("  ", name)

async def main():
    srv = serve(); base = f"http://127.0.0.1:{srv.server_address[1]}/index.html"
    OUT.mkdir(parents=True, exist_ok=True)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=ARGS)
        pg = await b.new_page(viewport={"width": 900, "height": 900}, device_scale_factor=1)
        async def go(query, wait=1600):
            await pg.goto(base + query); await pg.wait_for_timeout(wait)
        await go("?lang=ro&joc=jocul-inventat&samanta=5"); await shot(pg, "joc-3d", selector="#stage")
        await go("?lang=ro&joc=paznicul-stelar&samanta=4", 2600); await shot(pg, "timp-real", selector="#stage")
        await go("?lang=ro&joc=stinge-luminile&samanta=9"); await pg.click("#menubtn"); await pg.click("#stereobtn"); await pg.wait_for_timeout(900); await shot(pg, "stereo", selector="#stage")
        await go("?lang=ro&mod=2d&joc=sudoku&samanta=3"); await pg.click("#menubtn"); await pg.wait_for_timeout(300); await shot(pg, "meniu", clip={"x": 0, "y": 0, "width": 900, "height": 620})
        await go("?lang=ro&mod=2d&joc=diferente-in-fractal&samanta=6"); await pg.click("#menubtn"); await pg.click("#mapbtn"); await pg.click("#menubtn"); await pg.wait_for_timeout(700); await shot(pg, "harta", selector="#mapbox")
        await go("?lang=ro&mod=2d&joc=arheologul&samanta=9"); await pg.click("#menubtn"); await pg.click("#hallbtn"); await pg.click("#menubtn"); await pg.wait_for_timeout(500); await shot(pg, "sala", selector="#hall")
        await b.close()
    srv.shutdown()

asyncio.run(main())
