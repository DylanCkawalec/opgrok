# Jobs, polling and downloads

Anything that takes more than a moment returns a job. You start it, poll it, then download the result and check its hash. Your agent never touches a server file path.

## 1. Start

A start call answers at once with a job id and a state of `queued`. The id's shape depends on the family:

| Family | Start | Poll |
|---|---|---|
| Account jobs (`image`, `sound`, `video_10s`, `game_build`, `art_pack`) | `job_submit` | `job_get`, `jobs_list` |
| Studio and engine jobs (renders, builds, playtests) | the tool that starts the work | `gravy.job.status`, `gravy.job.get`, `gravy.jobs.get`, or the family's own `*.status` tool |

Any call that spends groks carries an `idempotency_key`. Reusing a key repeats the same call and never spends twice. Use a new key for each new action.

## 2. Poll

Poll with the tool that matches the start call. A job moves through these states:

```text
queued -> running -> done
                  -> failed
                  -> cancelled
```

- `progress` shows `{done, total, pct, note}` where the tool reports it.
- `gravy.job.get` takes `since_seq`, so you read the new events only and don't re-read the log.
- Poll every 5 to 10 seconds. A render of a 30-second video finishes in minutes, not seconds. Don't poll faster than your rate limit allows: every poll is a call.
- Stop at `done`, `failed` or `cancelled`. A `failed` job returns a typed error with a reason. Nothing is half-charged: a failed paid job releases its hold.
- A job that stays `queued` is waiting for a free slot. Each person can have 4 calls in flight, and the server runs heavy work one job at a time.

## 3. Read the result

A finished job returns `result`, and for files, an `artifacts` list:

```json
{
  "artifacts": [
    { "ref": "art-0123456789abcdef0123456789abcdef", "name": "master_1080p.mp4", "sha256": "<64 hex>", "bytes": 12345678 }
  ]
}
```

- `ref` is an opaque id, `art-` followed by 32 hex characters. It never contains a path.
- `sha256` and `bytes` describe the file you're about to download.
- A ref belongs to one account. Another account's ref and a missing ref both answer `E_NOT_FOUND`.

## 4. Download

Find the download capability with `gateway.search` (`download artifact`). Call it with the `ref`. The answer gives you the address to `GET` and the headers to send. Send your bearer token as you do for the tools.

The response streams the bytes and sets `X-Content-SHA256`.

```bash
curl -sS -o result.mp4 -D headers.txt \
  -H 'authorization: Bearer <YOUR_TOKEN>' \
  '<ADDRESS_FROM_THE_ANSWER>'

sha256sum result.mp4                    # must equal the sha256 in the artifact
grep -i '^x-content-sha256' headers.txt # must equal it too
```

If the two hashes differ from the artifact's `sha256`, discard the file and download again. Report the mismatch with the job id.

If the answer is `E_DOOR_NOT_MOUNTED`, the download door isn't reachable on this server right now. The file and its hash are ready and nothing is lost. Retry after a minute.

## 5. See it in the app

Every result also shows up in the account's Library and **My work** in the app, usually within a few seconds of the job reaching `done`. The person can watch it, keep it, or let it go there.

## Getting your own media in

Bring your own clips, stills or audio with the upload capability, if your list has one (`gateway.search` for `upload media`). It takes the bytes, not a path, and returns an asset id you can use in later steps. When your list has no upload capability, build from the server's own sample footage, procedural looks and voices instead (see [make-a-video.md](make-a-video.md)).
