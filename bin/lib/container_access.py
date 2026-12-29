"""Check public access to the CLI image without a container engine or saved login."""

import hashlib
import json
import re
import sys
from http.client import HTTPException
from urllib.error import HTTPError
from urllib.request import Request, urlopen

TOKEN = "https://ghcr.io/token?service=ghcr.io&scope=repository:nhs-rust/nhs:pull"
ROOT = "https://ghcr.io/v2/nhs-rust/nhs"
INDEX = "application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json"
IMAGE = "application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json"
METADATA_LIMIT = 1 << 20


def fetch(url, token=None, accept="application/json", limit=METADATA_LIMIT):
    request = Request(url, headers={"Accept": accept})
    if token:
        # GHCR can redirect blob downloads to storage outside the registry.
        request.add_unredirected_header("Authorization", f"Bearer {token}")
    try:
        with urlopen(request, timeout=30) as response:
            if response.status != 200:
                raise ValueError(f"HTTP {response.status} fetching {url}")
            data = response.read(limit + 1)
    except HTTPError as error:
        error.close()
        raise ValueError(f"HTTP {error.code} fetching {url}") from None
    except (OSError, HTTPException) as error:
        raise ValueError(f"{type(error).__name__} fetching {url}") from None
    if len(data) > limit:
        raise ValueError(f"response exceeds {limit} bytes for {url}")
    return data


def digest(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def metadata(data, kind):
    try:
        value = json.loads(data)
    except ValueError:
        raise ValueError(f"HTTP 200 with invalid JSON for {kind}") from None
    if not isinstance(value, dict):
        raise ValueError(f"expected a JSON object for {kind}")
    if kind in ("index", "manifest") and value.get("schemaVersion") != 2:
        raise ValueError(f"unsupported {kind} schema")
    return value


def download(token, descriptor, kind):
    expected, size = descriptor["digest"], descriptor["size"]
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", expected):
        raise ValueError("expected a SHA-256 descriptor")
    limit = 64 << 20 if kind == "layer" else METADATA_LIMIT
    if type(size) is not int or not 0 < size <= limit:
        raise ValueError(f"invalid descriptor size for {expected}")
    path, accept = ("manifests", IMAGE) if kind == "manifest" else ("blobs", "*/*")
    data = fetch(f"{ROOT}/{path}/{expected}", token, accept, size)
    if len(data) != size or digest(data) != expected:
        raise ValueError(f"size or SHA-256 mismatch for {expected}")
    if kind != "layer":
        return metadata(data, kind)


def check_image(token, index, arch):
    matches = [
        entry
        for entry in index["manifests"]
        if entry.get("platform", {}).get("os") == "linux"
        and entry["platform"].get("architecture") == arch
    ]
    if len(matches) != 1:
        raise ValueError(f"expected one image, found {len(matches)}")
    image = download(token, matches[0], "manifest")
    config = download(token, image["config"], "config")
    if config["os"] != "linux" or config["architecture"] != arch:
        raise ValueError("image configuration disagrees with the index")
    layers = image["layers"]
    if not isinstance(layers, list) or not layers:
        raise ValueError("missing image layers")
    for layer in layers:
        download(token, layer, "layer")
    return matches[0]["digest"]


def check(version):
    if not re.fullmatch(r"[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}", version):
        raise ValueError("invalid container tag")
    token = metadata(fetch(TOKEN), "token").get("token")
    if not isinstance(token, str) or not token.strip():
        raise ValueError("missing anonymous registry token")
    for tag in dict.fromkeys([version, "latest"]):
        data = fetch(f"{ROOT}/manifests/{tag}", token, INDEX)
        index = metadata(data, "index")
        for arch in ("amd64", "arm64"):
            try:
                verified = check_image(token, index, arch)
            except (ValueError, KeyError, TypeError, AttributeError) as error:
                raise ValueError(f"{tag} linux/{arch}: {error}") from None
            print(f"{tag} linux/{arch} verified {verified}")
        print(f"{tag} index {digest(data)}")


if __name__ == "__main__":
    try:
        check(sys.argv[1])
    except (ValueError, KeyError, TypeError) as error:
        sys.exit(f"Anonymous container check failed: {error}")
