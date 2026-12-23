// The `bash` the runner finds first on its PATH. Today's runner doesn't pass a
// workflow's own `env:` to the guard (job-started.sh). Should a later one, a
// workflow could set BASH_ENV or LD_PRELOAD and have its code run before the
// guard's first line. This is a static binary (the loader's variables don't
// touch it): it drops those and starts the real bash. For the guard itself it keeps only what the guard reads.
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#define GUARD "/opt/woke-guard/job-started.sh"
#define MAX_ENV 65536

static const char *GUARD_KEEPS[] = {
  "GITHUB_ACTOR=", "GITHUB_TRIGGERING_ACTOR=", "GITHUB_REPOSITORY=", "GITHUB_EVENT_NAME=", "GITHUB_RUN_ID=", NULL
};
static const char *DROPPED[] = {
  "LD_", "BASH_ENV=", "ENV=", "BASH_FUNC_", "SHELLOPTS=", "BASHOPTS=", "PS4=", "GLIBC_TUNABLES=", "GCONV_PATH=", "LOCPATH=", NULL
};

static int starts(const char *s, const char **list) {
  for (; *list; list++) if (!strncmp(s, *list, strlen(*list))) return 1;
  return 0;
}

int main(int argc, char **argv, char **envp) {
  static char *env[MAX_ENV + 2];
  int guard = 0, n = 0;
  for (int i = 1; i < argc; i++) if (strstr(argv[i], GUARD)) guard = 1;
  for (char **e = envp; *e && n < MAX_ENV; e++)
    if (guard ? starts(*e, GUARD_KEEPS) : !starts(*e, DROPPED)) env[n++] = *e;
  if (guard) env[n++] = "PATH=/usr/bin:/bin";
  env[n] = NULL;
  argv[0] = "bash";
  execve("/bin/bash", argv, env);
  perror("clean-bash");
  return 127;
}
