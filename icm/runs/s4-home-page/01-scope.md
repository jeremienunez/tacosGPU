# TG-010 · A home page that runs the engine

The owner asked for a project site in the « 128 signes » direction, where
a visitor tries the engine on the home page itself, with a chat, live
figures (tokens per second and the like), the pick for the visitor's
hardware and a link to star the repository. Base: `b409348`.

- Give the [browser API](../../../docs/WEB.md) a conversation. Lay it out
  with the core's existing [chat template](../../../docs/TEXT.md), on the
  CPU and WebGPU paths, and keep the plain continuation unchanged.
- Build a static page from the worker build. No framework, no analytics,
  no request before a click. Fonts come from pinned npm packages under
  OFL-1.1 and stay outside Git, like the weights.
- Show only what the page measures or the repository records. Present the
  larger models as not in this build.
- Check the page in Chrome with the pinned model, from the download to a
  stop and a restart. No deployment. Putting the page online is a separate
  decision of the owner.
