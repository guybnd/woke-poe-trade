# A GitHub Actions runner for this repo's Tests workflow, sealed off from the
# machine it runs on: no sudo, no docker, none of the machine's folders. See
# "Runners on the devbox" in DEVELOPING.md. Built and started by devbox-runner.sh.
#
# Ubuntu 26.04 like GitHub's ubuntu-latest, so fonts and Chromium draw the same.
FROM ubuntu:26.04 AS shim
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev
COPY clean-bash.c /
RUN gcc -static -O2 -Wall -Werror -o /clean-bash /clean-bash.c

FROM ubuntu:26.04
ARG RUNNER_VERSION
ARG RUNNER_SHA256
ARG PLAYWRIGHT_VERSION
ENV DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8
# Chromium's system packages are Playwright's own list for the version in
# testing/package-lock.json; the rest is what the workflow calls.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl gh git jq nftables unzip zip xz-utils procps python3 xvfb xauth libgtk-3-0t64 nodejs npm libicu-dev \
 && npx --yes playwright@${PLAYWRIGHT_VERSION} install-deps chromium \
 && rm -rf /var/lib/apt/lists/* /root/.npm
# The native app's check (native-check.yml): Rust as the release has it (native-release.yml), a C
# compiler, what its window library links with, and a Vulkan driver that needs no graphics card.
ARG RUST_VERSION=1.100.1
ARG RUST_SHA256=cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea
RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential clang cmake pkg-config libasound2-dev libfontconfig-dev libfreetype-dev libssl-dev libdbus-1-dev \
      libwayland-dev libx11-xcb-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libvulkan1 mesa-vulkan-drivers \
 && rm -rf /var/lib/apt/lists/* \
 && curl -fsSL -o /tmp/rust.tar.xz "https://static.rust-lang.org/dist/rust-${RUST_VERSION}-x86_64-unknown-linux-gnu.tar.xz" \
 && echo "${RUST_SHA256}  /tmp/rust.tar.xz" | sha256sum -c - \
 && mkdir /tmp/rust && tar xJf /tmp/rust.tar.xz -C /tmp/rust --strip-components 1 \
 && /tmp/rust/install.sh --prefix=/usr/local --disable-ldconfig --components=rustc,cargo,rust-std-x86_64-unknown-linux-gnu \
 && rm -rf /tmp/rust /tmp/rust.tar.xz
RUN useradd --create-home --uid 1501 runner
RUN curl -fsSL -o /tmp/r.tgz "https://github.com/actions/runner/releases/download/v${RUNNER_VERSION}/actions-runner-linux-x64-${RUNNER_VERSION}.tar.gz" \
 && echo "${RUNNER_SHA256}  /tmp/r.tgz" | sha256sum -c - \
 && mkdir /opt/runner-dist && tar xzf /tmp/r.tgz -C /opt/runner-dist && rm /tmp/r.tgz
# The guard, owned by root. `bash` comes first on PATH, see clean-bash.c. (/runner
# belongs to the jobs, since the runner updates itself there: the owner's own jobs
# are trusted not to break it.)
COPY --from=shim /clean-bash /opt/woke-guard/bin/bash
COPY job-started.sh job-completed.sh start.sh net.sh /opt/woke-guard/
RUN chmod 0755 /opt/woke-guard/*.sh /opt/woke-guard/bin/bash && mkdir /runner && chown runner:runner /runner
ENV PATH=/opt/woke-guard/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    ACTIONS_RUNNER_HOOK_JOB_STARTED=/opt/woke-guard/job-started.sh \
    ACTIONS_RUNNER_HOOK_JOB_COMPLETED=/opt/woke-guard/job-completed.sh \
    RUNNER_MANUALLY_TRAP_SIG=1
WORKDIR /runner
# Root only for the network rules; net.sh starts the rest as the user `runner`.
ENTRYPOINT ["/opt/woke-guard/net.sh"]
