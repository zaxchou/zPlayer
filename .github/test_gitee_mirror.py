import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import gitee_mirror as m


class Mirror(unittest.TestCase):
    def setUp(self):
        self.tag = "v1.5.2"
        self.files = {name: name.encode() for name in m.package_names("1.5.2")}
        self.files[m.SUMS] = "".join(f"{hashlib.sha256(b).hexdigest()}  {n}\n"
                                    for n, b in self.files.items()).encode()
        self.release = dict(draft=False, prerelease=False, tag_name=self.tag, assets=[
            dict(name=n, size=len(b), state="uploaded", digest="sha256:"+hashlib.sha256(b).hexdigest(),
                 browser_download_url=f"{m.GITHUB}/releases/download/{self.tag}/{n}")
            for n, b in self.files.items()])
        _, self.assets = m.inventory(self.release)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.remote = {}
        self.writes = []
        self.row = None
        self.branch = None
        self.fail = False
        self.enterContext(patch.object(m, 'request', self.request))
        self.enterContext(patch.object(m.time, 'sleep'))
        self.enterContext(patch.object(m, 'signature', return_value=''))
        self.verify = self.enterContext(patch.object(m, 'verify_record'))
        self.enterContext(patch('builtins.print'))

    def request(self, url, *, method="GET", fields=None, file=None, dest=None, limit=None):
        if method != "GET":
            self.writes.append((method, url))
        if url == m.API:
            return dict(id=m.REPO_ID, private=False, public=True, default_branch=self.branch)
        if url == m.LATEST:
            return self.release
        if url == m.API + '/contents/README.md':
            self.assertIsNone(self.branch)
            self.branch = fields['branch']
        elif url.endswith('/branches'):
            return []
        elif url.endswith('/releases/latest'):
            return self.row
        elif url.endswith('/releases') and method == 'POST':
            self.assertEqual(fields['prerelease'], 'true')
            self.row = dict(id=9, tag_name=self.tag, prerelease=True)
            return self.row
        elif url.split('?')[0].endswith('/releases'):
            return [self.row] if self.row else []
        elif method == 'PATCH':
            self.assertEqual(self.remote, self.files)
            self.row['prerelease'] = False
        elif file:
            self.assertNotIn(file.name, self.remote)
            self.remote[file.name] = file.read_bytes()
        elif 'attach_files' in url:
            return [dict(name=n, size=len(b)) for n,b in self.remote.items()]
        elif dest:
            name = url.split('/')[-1]
            if url.startswith(m.GITHUB):
                dest.write_bytes(self.files[name])
            else:
                self.assertTrue(url.startswith(m.GITEE + '/releases/download/'))
                dest.write_bytes(b'<html>' if self.fail else self.remote[name])
        else:
            raise AssertionError(url)

    def sync(self, verify=False):
        m.stage(self.folder, self.assets)
        m.sync(self.folder, self.tag, self.assets, verify)

    def test_sync_and_public_retry_without_overwrites(self):
        self.sync()
        self.assertFalse(self.row['prerelease'])
        self.assertEqual(self.remote, self.files)
        self.writes.clear()
        self.sync()
        self.sync(True)
        self.assertEqual(self.writes, [])

    def test_stable_record_not_rewritten_on_failure(self):
        self.sync()
        self.writes.clear()
        self.verify.side_effect = ValueError("Untrusted record")
        with self.assertRaises(ValueError):
            self.sync(True)
        self.assertEqual(self.writes, [])

    def test_incomplete_mirror_never_promoted(self):
        self.fail = True
        with self.assertRaises(ValueError):
            self.sync()
        self.assertTrue(self.row['prerelease'])
        self.fail = False
        self.sync()
        self.assertFalse(self.row['prerelease'])

    def test_verification_cannot_initialize(self):
        with self.assertRaises(ValueError):
            self.sync(True)
        self.assertEqual(self.writes, [])

    def test_poll_and_preview_guards(self):
        self.sync()
        self.assertFalse(m.due(self.release, self.assets))
        self.row["prerelease"] = True
        r = dict(self.release, target_commitish="1"*40)
        data = {"/actions/workflows/gitee.yml": {"workflow_runs": [{"status": "in_progress"}]}}
        req = self.request

        def fetch(url):
            for path, reply in data.items():
                if path in url:
                    return reply
            return req(url)
        with patch.object(m, "request", fetch):
            self.assertFalse(m.due(r, self.assets))
            data["/actions/workflows/gitee.yml"]["workflow_runs"] = []
            data["/actions/workflows/release.yml"] = dict(workflow_runs=[dict(
                id=87, head_sha=r["target_commitish"], conclusion="success",
                head_repository={"full_name": "zaxchou/zPlayer"})])
            jobs = [dict(name=name, conclusion="success") for name in ("publish", "validate", "tested")]
            data["/actions/runs/87/jobs"] = dict(jobs=jobs)
            self.assertFalse(m.due(r, self.assets))
            jobs.append(dict(name="updater", conclusion="success"))
            self.assertTrue(m.due(r, self.assets))

    def test_wrong_or_duplicate_source(self):
        for release in (dict(self.release, prerelease=True), dict(self.release, draft=True),
                        dict(self.release, tag_name='v1.5.2/..'), dict(self.release, assets=self.assets[:-1]),
                        dict(self.release, assets=self.assets+self.assets)):
            with self.assertRaises(ValueError):
                m.inventory(release)
        self.assets[0]['browser_download_url'] = 'https://example.org/other.zip'
        with self.assertRaises(ValueError):
            m.inventory(self.release)

    def test_manifest_must_match_even_when_file_digest_matches(self):
        self.files[m.SUMS] = b'partial'
        self.assets[-1].update(size=7, digest='sha256:'+hashlib.sha256(b'partial').hexdigest())
        with self.assertRaises(ValueError):
            self.sync()
        self.assertEqual(self.writes, [])

    def test_existing_corruption_never_overwritten(self):
        self.sync()
        self.remote[m.SUMS] = b'corrupt'
        self.writes.clear()
        with self.assertRaises(ValueError):
            self.sync()
        self.assertEqual(self.writes, [])


if __name__ == '__main__':
    unittest.main()
