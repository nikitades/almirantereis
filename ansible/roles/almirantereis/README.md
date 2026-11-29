# almirantereis role

Runs the air quality bot (`nikitades/almirantereis` image) with docker compose in `almirantereis_dir`:
templates `config.yaml`, `secrets.yaml` (owned by the container user 65532, mode 0400) and `compose.yaml`,
then brings the stack up; config or secret changes restart it. History lives in the `history` volume.

Needs docker with the compose plugin and the `community.docker` collection.

Required variables: `almirantereis_chat_id`, `almirantereis_telegram_token`, `almirantereis_ha_token`
(the tokens belong in a vault). Everything else is in `defaults/main.yml`; thresholds go in `almirantereis_air`.

```yaml
- hosts: home
  become: true
  roles:
    - role: almirantereis
      vars:
        almirantereis_chat_id: -1001234567890
```

To reuse it from another repo, point `roles_path` at this directory or install it with
`ansible-galaxy role install git+https://github.com/nikitades/almirantereis.git` (the role is under `ansible/roles`,
so a symlink or a copy is usually simpler).
