# Run all unit tests and integration tests
[group('test')]
test_all: test doc_test

[group('test')]
test test_name="":
    cargo test {{ test_name }}

[group('test')]
doc_test:
    cargo test --doc
