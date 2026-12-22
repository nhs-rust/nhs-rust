# nhs-cli

The `nhs` command: NHS data from the command line.

## Install

From a checkout of the repository:

```sh
cargo install --path nhs-cli
```

## nhs fake

Generate fake data with [nhs-fake](../nhs-fake/), for tests and demos.

```sh
nhs fake                                  # 10 fake GP practices as epraccur CSV
nhs fake etr -n 5                         # 5 fake NHS trusts
nhs fake epd -n 1000 -o epd.csv           # 1,000 prescribing rows
nhs fake nhs-number -n 20 --seed 7        # 20 fake NHS numbers
nhs fake all -n 100 -o fake-data          # every kind, into a directory
```

Kinds: `epraccur` (default), `etr`, `wlhb`, `eccg`, `eauth`, `epd`, `nhs-number`, and `all`. The same `--seed` gives the same data. Existing files are not overwritten without `--force`. Run `nhs fake --help` for every option.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
