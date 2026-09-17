# What changed lately

Documents by their last change, newest first. The date is
maintained by git-lex at commit time (updatedDate) — documents
that predate the stamping appear once they are next saved.

```sparql
SELECT ?doc ?date
WHERE { ?doc <https://repolex.ai/ontology/git-lex/updatedDate> ?date }
ORDER BY DESC(?date)
LIMIT 20
```
