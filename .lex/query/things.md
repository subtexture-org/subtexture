# Everything in this repo, by class

Counts every typed thing in the live view — documents, commits,
files, facts of every class. A quick shape-of-the-repo check.

```sparql
SELECT ?class (COUNT(?s) AS ?count)
WHERE { ?s a ?class }
GROUP BY ?class
ORDER BY DESC(?count)
```
