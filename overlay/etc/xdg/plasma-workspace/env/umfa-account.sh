# Plasma reads this at login, before it starts: what an update added for each
# account. Plasma takes this file into its own shell, so it only runs a program.
if [ -x /usr/lib/umfa/account-update ]; then /usr/lib/umfa/account-update || true; fi
