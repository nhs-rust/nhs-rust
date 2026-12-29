"""Offline checks of the anonymous pull using a synthetic two-platform registry."""

import hashlib
import io
import json
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch
from urllib.error import HTTPError

import container_access as registry


class ContainerAccess(unittest.TestCase):
    def setUp(self):
        self.files = {registry.TOKEN: b'{"token":"anonymous"}'}
        self.index = {
            "schemaVersion": 2,
            "manifests": [self.image(a) for a in ("amd64", "arm64")],
        }
        self.files[registry.ROOT + "/manifests/0.2.4"] = json.dumps(self.index).encode()
        self.latest = registry.ROOT + "/manifests/latest"
        self.output = io.StringIO()

    def store(self, data, kind="blobs"):
        digest = "sha256:" + hashlib.sha256(data).hexdigest()
        self.files[f"{registry.ROOT}/{kind}/{digest}"] = data
        return {"digest": digest, "size": len(data)}

    def image(self, arch):
        platform = {"os": "linux", "architecture": arch}
        config = self.store(json.dumps(platform).encode())
        manifest = {
            "schemaVersion": 2,
            "config": config,
            "layers": [self.store(b"shared"), self.store(arch.encode())],
        }
        return dict(
            self.store(json.dumps(manifest).encode(), "manifests"), platform=platform
        )

    def serve(self, request, timeout):
        self.assertGreater(timeout, 0)
        url = request.full_url
        if url == registry.TOKEN:
            self.assertFalse(request.has_header("Authorization"))
        else:
            self.assertEqual(request.get_header("Authorization"), "Bearer anonymous")
            # Only the registry request should carry the anonymous token.
            self.assertNotIn("Authorization", request.headers)
        if url not in self.files:
            raise HTTPError(url, 404, "missing", {}, None)
        response = io.BytesIO(self.files[url])
        response.status = 200
        return response

    def check(self):
        self.files[self.latest] = json.dumps(self.index).encode()
        with (
            patch.object(registry, "urlopen", self.serve),
            redirect_stdout(self.output),
        ):
            registry.check("0.2.4")

    def test_both_tags_and_architectures(self):
        self.check()
        for tag in ("0.2.4", "latest"):
            for arch in ("amd64", "arm64"):
                self.assertIn(
                    f"{tag} linux/{arch} verified sha256:", self.output.getvalue()
                )

    def test_missing_child_manifest(self):
        child = self.index["manifests"][1]
        del self.files[registry.ROOT + "/manifests/" + child["digest"]]
        with self.assertRaisesRegex(ValueError, "0.2.4 linux/arm64: HTTP 404"):
            self.check()

    def test_corrupt_or_missing_second_layer(self):
        url = next(url for url, data in self.files.items() if data == b"amd64")
        for body, error in [
            (b"wrong", "mismatch"),
            (b"x", "mismatch"),
            (b"too big", "exceeds"),
            (None, "HTTP 404"),
        ]:
            with self.subTest(body=body), self.assertRaisesRegex(ValueError, error):
                if body is None:
                    del self.files[url]
                else:
                    self.files[url] = body
                self.check()
        self.assertEqual(self.output.getvalue(), "")

    def test_wrong_platform_in_config(self):
        entries = self.index["manifests"]
        entries[1].update(digest=entries[0]["digest"], size=entries[0]["size"])
        with self.assertRaisesRegex(ValueError, "latest linux/arm64: .*disagrees"):
            self.check()

    def test_incomplete_or_ambiguous_index(self):
        arm = self.index["manifests"].pop()
        with self.assertRaisesRegex(ValueError, "latest linux/arm64: .*found 0"):
            self.check()
        self.index["manifests"].extend([arm, arm])
        with self.assertRaisesRegex(ValueError, "latest linux/arm64: .*found 2"):
            self.check()

    def test_invalid_descriptors(self):
        for change in (
            {"size": -1},
            {"size": True},
            {"size": 1 << 30},
            {"digest": "bad"},
        ):
            with (
                self.subTest(change=change),
                self.assertRaisesRegex(ValueError, "descriptor"),
            ):
                self.index["manifests"][0] = dict(self.image("amd64"), **change)
                self.check()

    def test_registry_errors(self):
        for body, error in [
            (b"{}", "missing anonymous"),
            (b"<html>unavailable</html>", "HTTP 200 with invalid JSON"),
            (b"x" * (registry.METADATA_LIMIT + 1), "exceeds"),
        ]:
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                self.files[registry.TOKEN] = body
                self.check()

    def test_no_layers(self):
        image = {
            "schemaVersion": 2,
            "config": self.store(b'{"os":"linux","architecture":"amd64"}'),
            "layers": [],
        }
        self.index["manifests"][0].update(
            self.store(json.dumps(image).encode(), "manifests")
        )
        with self.assertRaisesRegex(ValueError, "missing image layers"):
            self.check()


if __name__ == "__main__":
    unittest.main()
