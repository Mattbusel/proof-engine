# Render a seamless VJ loop

Render a seamless Lorenz camera orbit and encode it for a VJ set or LED wall. Use for reproducible headless stage visuals, frame sequences or a loopable H.264 clip.

## Claude Code

~~~text
/plugin marketplace add Mattbusel/proof-engine
/plugin install lorenz-vj-loop@lorenz-vj-loop-tools
~~~

## Codex

~~~sh
codex plugin marketplace add Mattbusel/proof-engine
~~~

Open the plugin browser with /plugins, install **lorenz-vj-loop** and start a new session.

## Local and CI usage

Use [the local guide](skills/lorenz-vj-loop/SKILL.md) for inputs and result interpretation. The CLI runs on your own files. Install the [published executable](https://github.com/Mattbusel/proof-engine/releases/tag/vj-loop-v0.4.1) or build it from this repository. The Linux x64 release has SHA-256 digest

27714083adfa95f7785c0309f85063a3b13cf9f2558e5a0ba2e2e29e228ffcbe

For GitHub Actions, copy the [manual workflow](skills/lorenz-vj-loop/assets/check.yml) to .github/workflows/ and adjust its inputs. The action is pinned to the tested source revision and verifies the binary before running it. [View the integration tests](https://github.com/Mattbusel/proof-engine/actions/workflows/test-agent-plugin.yml).
