# TG-010 · The hosted checks in a folder of their own

On 2027-01-02 I asked for a clean cut of the hosted checks in one folder, rather than in hooks of npm.
What each job runs is now a script of [ci/](../../../ci/README.md), which runs at home too. The names of
the jobs, their triggers and their limits of time stay.

The same branch corrects what the review of 2027-01-01 found and left open:

| Found | Becomes |
| :--- | :--- |
| A prompt without room on the card closed the model of the page | The model stays open, and the refusal keeps its reason |
| The native program stopped on a panic when the driver lost the card | It says that the card is lost |
| The proof on short texts passed without a card | One test for each kind of card, which fails without it |
| The checks of literals skipped the native crate | They read it |
| The bench lost the reason of a refusal that came with the prompt | It keeps it |
| W57 said more than what was compared | It says what it holds |

No new scenario: the sentences and the tests that were there follow.
