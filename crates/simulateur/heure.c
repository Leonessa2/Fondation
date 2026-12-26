/* L'heure du banc (`simuler --vrai`), pour le vrai serveur et sa base PostgreSQL, par LD_PRELOAD :
 *   gcc -shared -fPIC -O2 -o /cible/heure.so crates/simulateur/heure.c -ldl
 * HEURE_FICHIER : deux entiers de 64 bits, l'heure voulue et l'horloge monotone au moment où elle a été écrite (µs).
 * L'heure avance ensuite toute seule, de moins d'une seconde ; elle ne change de seconde que si le simulateur l'écrit.
 * HEURE_LIBRE=1 : elle avance normalement. Il le faut pour essayer des demandes simultanées : PostgreSQL compte sur l'heure
 * pour couper un blocage croisé (deadlock_timeout), et une heure figée le ferait durer toujours. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

static volatile int64_t *heure;

static int64_t lire(void) {
  static int (*vrai)(clockid_t, struct timespec *);
  if (!vrai) vrai = dlsym(RTLD_NEXT, "clock_gettime");
  if (!heure) {
    const char *nom = getenv("HEURE_FICHIER");
    int f = nom ? open(nom, O_RDONLY) : -1;
    void *p = f < 0 ? MAP_FAILED : mmap(0, 16, PROT_READ, MAP_SHARED, f, 0);
    if (f >= 0) close(f);
    if (p == MAP_FAILED) {
      struct timespec t;
      vrai(CLOCK_REALTIME, &t);
      return t.tv_sec * 1000000LL + t.tv_nsec / 1000;
    }
    heure = p;
  }
  struct timespec m;
  vrai(CLOCK_MONOTONIC, &m);
  int64_t passe = m.tv_sec * 1000000LL + m.tv_nsec / 1000 - heure[1];
  if (passe < 0) passe = 0;
  if (passe > 900000 && !getenv("HEURE_LIBRE")) passe = 900000;
  return heure[0] + passe;
}

int clock_gettime(clockid_t c, struct timespec *t) {
  static int (*vrai)(clockid_t, struct timespec *);
  if (!vrai) vrai = dlsym(RTLD_NEXT, "clock_gettime");
  if (c != CLOCK_REALTIME && c != CLOCK_REALTIME_COARSE) return vrai(c, t);
  int64_t us = lire();
  t->tv_sec = us / 1000000;
  t->tv_nsec = us % 1000000 * 1000;
  return 0;
}

int gettimeofday(struct timeval *t, void *zone) {
  (void)zone;
  int64_t us = lire();
  t->tv_sec = us / 1000000;
  t->tv_usec = us % 1000000;
  return 0;
}

time_t time(time_t *t) {
  time_t s = lire() / 1000000;
  if (t) *t = s;
  return s;
}
