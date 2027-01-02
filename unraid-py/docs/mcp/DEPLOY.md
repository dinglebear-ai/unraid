---
title: Run it in Docker
created: 2026-07-25
updated: 2027-01-02
---

# Run it in Docker

Run one server that stays on, so several apps or computers can use it. To start it without Docker, see
[Setup](../SETUP.md).

**Run only one copy.** Each copy counts its own requests and keeps its own live readings and sign-ins. Two copies could
together go over Unraid's limit of requests and give different answers.

## Your settings

Both ways below need these in `~/.unraid-mcp/.env`, on the computer that runs Docker:

```bash
UNRAID_API_URL=https://tower.local/graphql
UNRAID_API_KEY=your-api-key

# Make your own with: openssl rand -hex 32
UNRAID_MCP_BEARER_TOKEN=your-token
```

Leave `UNRAID_MCP_HOST` out of this file. Inside a container it must be `0.0.0.0`, and the image sets that.

The container doesn't start without all three. It can do without the token only if you use
[Google sign-in](../AUTHENTICATION.md#google-oauth-optional), or turn the check off for
[your own proxy](#behind-a-reverse-proxy).

## Docker Compose

```bash
git clone https://github.com/dinglebear-ai/unraid.git
cd unraid/unraid-py

# A Docker network for it. Skip this if you have one to use
docker network create unraid-mcp

# The folders it writes to. Make them yourself, or Docker makes them as root
mkdir -p logs backups

DOCKER_NETWORK=unraid-mcp docker compose up -d
```

This builds the image from the code and starts it. Check it with:

```bash
docker compose ps
curl http://localhost:6970/health
```

The network has to exist before you start, and it is called `jakenet` if you don't set `DOCKER_NETWORK`. To avoid
typing the name each time, save `DOCKER_NETWORK=unraid-mcp` in a file called `.env` in `unraid-py/`. Docker Compose
reads that file for this name, `PUID`, `PGID` and the port it opens.

| What | How it is set up |
|---|---|
| Who can reach it | Only this computer, at `127.0.0.1:6970`, and containers on the same Docker network |
| User | `1000:1000`, not root. Keep it, because the saved settings belong to that user |
| Limits | 1024 MB of memory and 1 CPU |
| Health check | Every 30 seconds it asks `/ready`, which also checks that Unraid answers |
| Docker's own logs | Three files of up to 10 MB |
| `./logs` | The server's log file |
| `./backups` | An extra folder at `/app/backups` |
| `unraid-mcp-credentials` | The server's own `~/.unraid-mcp`, such as saved Google sign-ins |

If you change the port, set `UNRAID_MCP_PORT` in both `~/.unraid-mcp/.env` and `unraid-py/.env`.

To let other computers connect, put a reverse proxy with HTTPS in front of it, or change `127.0.0.1` in
`docker-compose.yaml`. **Never do that with sign-in turned off.**

### Everyday commands

| To | Run |
|---|---|
| Start it | `just up` |
| Stop it | `just down` |
| Follow its logs | `just logs` |
| Update it | `git pull`, then `docker compose up -d --build` |

## Without Compose

```bash
docker run -d \
  --name unraid-mcp \
  --restart unless-stopped \
  -p 127.0.0.1:6970:6970 \
  --env-file ~/.unraid-mcp/.env \
  -v unraid-mcp-credentials:/home/mcp/.unraid-mcp \
  ghcr.io/dinglebear-ai/unraid-mcp:latest
```

The image is for `linux/amd64` computers. Besides `latest`, you can use a full version such as `1.2.3`, a shorter one
such as `1.2` or `1`, or `sha-<commit>`. To update, pull the image again, remove the container and run the command again.

To build it yourself, run `docker build -t unraid-mcp .` in `unraid-py/` and use `unraid-mcp` as the image name.

Write values in an `--env-file` without quotes, because Docker keeps them as part of the value.

## If you need your own certificate

`UNRAID_VERIFY_SSL` is a path inside the container, so share the file with it. Add this to the `docker run` command, or
the same under `volumes` in Compose:

```bash
-v /path/to/unraid.pem:/certs/unraid.pem:ro
```

Then set `UNRAID_VERIFY_SSL=/certs/unraid.pem`. Use only lowercase letters.

## Is it healthy?

- `/health` says whether the server itself runs. Anyone can ask.
- `/ready` also checks the settings and whether Unraid answers. It keeps its answer for 30 seconds. Only the server's own
  computer can ask without a token. With Docker that means from inside the container, which is what the health check
  does.

So `/health` can be fine while the container shows as unhealthy. Then the server runs, but can't reach Unraid. Look at the
logs, and check your address and key.

If the container stops right away with `required environment variables not set`, the lines below that name what is missing.

## Behind a reverse proxy

A reverse proxy such as SWAG, nginx, Caddy or Traefik gives the server an HTTPS address. Give the server a host name of
its own, and send everything on it to `http://unraid-mcp:6970`, from the same Docker network. Signing in with Google uses
more addresses than `/mcp`, such as `/auth/callback` and `/.well-known/`. For nginx:

```nginx
location / {
    proxy_pass http://unraid-mcp:6970;
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_buffering off;
    proxy_read_timeout 300s;
}
```

Your apps then connect to `https://<your host name>/mcp`. Keep the token on, unless the proxy asks people to sign in itself.

### If the proxy checks people instead

```bash
UNRAID_MCP_DISABLE_HTTP_AUTH=true
UNRAID_MCP_TRUST_PROXY=true
```

The container needs both, or it refuses to start.

**This removes the only check the server does itself.** Anyone who gets past the proxy, or around it, can run everything
your API key allows. So:

- Never do this without a proxy that checks everyone.
- Don't open the port to your network. Remove `ports:` from `docker-compose.yaml` and let the proxy reach the server over
  the Docker network, or keep `127.0.0.1:` in front of the port.

## More

- [Connect your app](CONNECT.md)
- [Who can use it](../AUTHENTICATION.md)
- [All settings](ENV.md)
