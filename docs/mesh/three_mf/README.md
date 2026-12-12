# 3MF

The shared registry recognizes 3MF. Its native package reader checks the ZIP
directory and accepts bounded part extraction through the shared ZIP/DEFLATE
implementation, without extracting anything to disk. The original package
can be written back unchanged. The shared API does not yet convert 3MF
geometry, resolve relationships or write a new model.

See [feature profiles](../../FEATURES.md) for codec availability.
