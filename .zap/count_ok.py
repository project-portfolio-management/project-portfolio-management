"""ZAP scan hook (AU-279). It writes the URLs of the target that answered 200 to /zap/out/ok-urls, so that the job can
fail when a scan reached nothing but refusals, and to /zap/out/cacheable the successful /api/ responses, outside
/api/public/, whose Cache-Control has public, or a max-age or s-maxage above zero, and no no-store.
scripts/zap-scan.sh sets PPM_ZAP_TARGET and reads both.

ZAP's own rule 10049 cannot do the second: its alerts are informational, which the packaged scans drop."""

import os


def may_be_kept(head):
    """Whether a response header block's Cache-Control has public, or a max-age or s-maxage above zero, and no
    no-store."""
    directives = {}
    for line in head.split("\r\n")[1:]:
        name, _, value = line.partition(":")
        if name.strip().lower() == "cache-control":
            for part in value.split(","):
                key, _, argument = part.strip().lower().partition("=")
                directives[key] = argument.strip('"')
    if "no-store" in directives:
        return False
    return "public" in directives or any(directives.get(key, "0") not in ("", "0") for key in ("max-age", "s-maxage"))


def zap_pre_shutdown(zap):
    target = os.environ["PPM_ZAP_TARGET"]
    answered, kept, start = set(), set(), 0
    while True:
        messages = zap.core.messages(start=start, count=500)
        if not messages:
            break
        for message in messages:
            head = message["responseHeader"]
            status = "".join(head.split(" ")[1:2])
            url = message["requestHeader"].split(" ")[1]
            if not url.startswith(target):
                continue
            if status == "200":
                answered.add(url)
            # /api/public/ is what anyone may read.
            path = url[len(target) :]
            if status.startswith("2") and path.startswith("/api/") and not path.startswith("/api/public/"):
                if may_be_kept(head):
                    kept.add(url)
        start += len(messages)
    for name, urls in (("ok-urls", answered), ("cacheable", kept)):
        with open("/zap/out/" + name, "w", encoding="utf-8") as out:
            out.writelines(url + "\n" for url in sorted(urls))
