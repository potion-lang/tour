# provide in a test

A test should not send a mail. Where the code takes its mailer with `= provided`, a test can `provide` another one, and the code stays as it is. Any entry can be replaced this way, `scoped` or not, and in every process.

It holds until the test's block ends, so each test begins with the program's own value. The last test has no `provide`, and gets `Smtp`.
