## User request

Run `vx just clawhub-sync`. The recipe failed at line 64 with exit code 1.

Command in the recipe:

```
vx npx clawhub@0.7.0 sync --root skills --all --no-input
```

Output:

```
┌  ClawHub sync
- Scanning for local skills
Roots with skills: ~/work/fpt-cli/fpt-cli/skills
- Parsing local skills
- Checking registry sync state
To sync: - fpt-cli  UPDATE 1.0.4 → 1.0.5  (3 files)
- Preparing fpt-cli@1.0.5
✖ MIT-0 license terms must be accepted to publish skills
Error: MIT-0 license terms must be accepted to publish skills
error: recipe `clawhub-sync` failed on line 64 with exit code 1
```

The sync is blocked because `clawhub@0.7.0` requires the MIT-0 license terms to be accepted before publishing skills, and the recipe runs with `--no-input` so there is no way to accept them interactively.
