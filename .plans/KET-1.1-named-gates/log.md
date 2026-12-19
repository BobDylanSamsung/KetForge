# KET-1.1 log

## 2026-12-20

- Deviation (S1): `Error::NonFiniteValue` was added in S1, not S3, because the S1 tests for a non-finite angle need it. S3 adds only `Error::NotUnitary`. No design change.
