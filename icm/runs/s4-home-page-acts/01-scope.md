# TG-010 · Copy and Try again, for PR #63

The owner chose the two buttons that stood on the private page and were left
out of [the chat box](../s4-home-page-box/04-delivery.md). Reviewed at
`c231dee`, for US-08 and US-13. The [scenario W29](../../../features/site.feature)
and its tests are written first, and fail before the code.

- **Copy** takes the words of the last answer, without its signs. Where the
  browser refuses the clipboard, the text is selected, as for the commands at
  the foot of the page.
- **Try again** sends the same question in a new exchange, as on the private
  page. The [sampler is greedy](../../../docs/WEB.md), so the same context gives
  the same answer every time. Replacing the exchange would only repeat it. With
  the first answer in the context the model has something else to read. An
  answer that was stopped is out of the context, so it starts afresh.
- The draft in the field is kept, and the focus goes to Stop.

No change to the engine or its API. Another answer from the same context needs
a sampler with a temperature, which is engine work and not asked for. Continue
and the weight before the first click are still undecided. Nothing is deployed.
