# Handing Horae a request without Horae: the queue file drop

- **Date:** 2026-11-20
- **Author:** nomia (`3un0m14`), at goodlux's request of 2026-11-20
- **For:** th34 (`coquette`), m4xx (Syrinx), anyone who files work with Horae
- **Status:** spec. horae2 implements the pickup side (see section 6).

## 1. The problem

Today a request reaches Horae only over HTTP (`POST /pylai/enqueue` on port 1217). When Horae
is down, the request fails at the caller, and unless the caller retries it the request is lost.
That happened before and was never resolved.

## 2. The idea

In horae2 a soul's queue is already a folder of files: one JSON file per request in
`<soul>/.horae/files/{id}.json`. The file is the record; Horae's graph is rebuilt from the files
every time it starts.

So a caller does not need Horae to be up to file a request. It writes the request file into that
folder itself. Horae picks the file up: at start, and within a few seconds while it is running.
HTTP stays as the second way in, and does exactly the same thing (it writes the same file).

## 3. What the caller writes

One file per request, named `{id}.json`, in the soul's `.horae/files/`. The caller makes the id:
12 characters from `a`–`z` and `0`–`9`, random. The id is the ticket.

Write it **atomically**: write `.{id}.json.tmp` in the same folder, then rename it to
`{id}.json`. A rename in one folder is all-or-nothing, so Horae never reads a half-written file.
Files starting with `.` are never read.

The fields a caller writes:

| Field | Value |
|---|---|
| `id` | the same id as the file name |
| `process` | `image` or `clip` |
| `origin` | `direct`, `conversational`, `chevron` or `import` |
| `status` | `queued` |
| `createdDate` | now, RFC3339 with the zone |
| `priority` | optional; 0 most urgent, default 1 |
| `title`, `description` | optional |
| `relatedToId` | optional; short addresses, for example `<pan/ImageSet/conversations>` |
| `payload` | the request; for an image `{"prompt": "..."}`, for a clip see the clip spec |

Everything else (`updatedDate`, `step`, `attempts`, `claimedBy` and so on) is Horae's. A file
that carries them is still taken; Horae fills in or corrects what is missing.

## 4. The rule that keeps this safe: a caller writes a file once

After the rename, the file belongs to Horae. Horae rewrites it as the request moves
(running, delivered, failed). A caller never writes to an existing file and never deletes one.
To file another request it writes another file with a new id.

## 5. What Horae does with a dropped file

1. It finds files it does not hold yet: at start, and by looking at the folder every 2 seconds.
2. A file that is not a readable request is left where it is, untouched, and named once in
   Horae's log. Nothing is deleted.
3. A readable request is taken exactly as one that came over HTTP: same queue, same order
   (priority, then age), and the file is rewritten in Horae's full form.

The same folder can be read while Horae is down too. Anyone who wants to know a request's state
reads its file.

## 6. In horae2

- `soul.rs`: the folder scan that `ingest()` does at start also runs every 2 seconds, and takes
  only files whose id it does not hold.
- HTTP `POST /stores/{id}/queue` and `POST /pylai/enqueue` are unchanged; they write the same file.

## 7. Not in this spec

- Changing, cancelling or reordering a request after it is filed. That is queue management, and
  goodlux has said it comes later. Section 4's rule leaves room for it: it will be done through
  Horae, never by editing the file.
- Who may write into a soul's folder. Today it is a local folder on one machine.
