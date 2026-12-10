$id-8347062915381264
title: Remote job execution
date: 2026/12/10
source: @ottojung
kind: requirement

The main system uses a small, fast disk. Most computational work can be
outsourced to a remote server. A job consists of a Dockerfile and a script
executed inside the resulting container. Submission returns a random job ID.
Previously built container layers can be reused. Results are exposed as
read-only downloadable files.

$id-1904826375196048
title: Disposable results under disk pressure
date: 2026/12/10
source: @ottojung
kind: requirement

When disk space is tight, delete completed result sets in least-recently
accessed order until there is enough free space for the next run.

$id-5761038492673518
title: Retain job input evidence for replay
date: 2026/12/10
source: @ottojung
kind: requirement

Retain job inputs smaller than one megabyte in full; for larger inputs
(including exactly one megabyte), retain their hashes. The retention period
is configurable, initially envisioned as one year. Retain sufficient job
metadata to support replay of deleted results when required inputs remain
available. Hashes alone do not guarantee recovery of missing input bytes.
