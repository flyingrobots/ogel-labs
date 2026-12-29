# SPDX-License-Identifier: Apache-2.0
.PHONY: test setup compose review

test setup compose review:
	@node scripts/lab.mjs $@

.PHONY: docker-test
docker-test:
	docker build --target tests -t ogel-labs-test:local .
	docker run --rm ogel-labs-test:local

.PHONY: bundle
bundle:
	@node scripts/lab.mjs bundle
	@node verify.mjs
