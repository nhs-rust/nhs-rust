"""Run after pnpm build with Python Playwright and its Chromium browser installed."""

from pathlib import Path
from urllib.parse import unquote, urlsplit

from playwright.sync_api import expect, sync_playwright

BUILD = Path(__file__).resolve().parents[1] / "build"


def serve(route):
    url = urlsplit(route.request.url)
    path = (BUILD / unquote(url.path).lstrip("/")).resolve()
    if url.netloc != "site.test" or not path.is_relative_to(BUILD):
        return route.abort()
    if path.is_dir():
        path /= "index.html"
    if not path.is_file():
        return route.fulfill(status=404, body="missing")
    route.fulfill(path=str(path))


def check_menu(page, name):
    button = page.locator(f".{name}-picker-button")
    menu = page.locator(f".{name}-picker-list")
    button.press("Enter")
    expect(menu).to_be_visible()
    box = menu.bounding_box()
    assert 0 <= box["x"] <= page.viewport_size["width"] - box["width"], (name, box)
    if name != "share":
        expect(menu).to_be_focused()
        page.keyboard.press("End")
        expect(menu.locator("[data-active]")).to_be_in_viewport()
    page.keyboard.press("Escape")
    expect(button).to_be_focused()
    expect(menu).to_be_hidden()


with sync_playwright() as playwright:
    browser = playwright.chromium.launch()
    page = browser.new_page(viewport={"width": 320, "height": 720})
    page.route("**/*", serve)
    page.goto("https://site.test/")
    example = page.locator("main pre")
    expect(example).to_have_attribute("tabindex", "0")
    page.keyboard.press("Tab")
    expect(page.locator(".skip-link")).to_be_focused()
    page.keyboard.press("Enter")
    expect(page.get_by_role("main")).to_be_focused()
    example.press("ArrowRight")
    page.wait_for_function("document.querySelector('pre').scrollLeft > 0")
    page.set_viewport_size({"width": 1400, "height": 900})
    expect(example).not_to_have_attribute("tabindex", "0")
    page.set_viewport_size({"width": 320, "height": 720})

    for code in ("en-us", "ar-eg"):
        page.locator(f'a[href="/locales/{code}/"]').first.click()
        direction = "rtl" if code == "ar-eg" else "ltr"
        expect(page.locator("html")).to_have_attribute("dir", direction)
        translations = page.locator(".translations a")
        expect(translations).to_have_count(5)
        for link in translations.all():
            expect(link).to_have_attribute("lang", link.get_attribute("href").split("/")[-2])
        expect(page.locator("main pre[tabindex='0']").first).to_be_visible()
        for picker in ("theme", "locale", "text-size", "share"):
            check_menu(page, picker)
        page.goto("https://site.test/")
    browser.close()
