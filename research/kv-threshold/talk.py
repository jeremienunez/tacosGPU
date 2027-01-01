"""Two long conversations written by the tested model itself, one French, one English.

    python3 talk.py http://127.0.0.1:PORT OUT

The address is a `llama-server` of the reference runtime that holds the model, with a
context of at least 12,288 tokens. Each conversation goes on, question after question,
until it is long enough for a text of the trials. The answers are drawn with a seed, not
the most likely token each time: a small model left to its first choice repeats itself.
"""
import json
import sys
import urllib.request
from pathlib import Path

ENOUGH, ANSWER, WARMTH, SEED = 8_400, 900, 0.7, 20270101
QUESTIONS = {
    "talk-fr": (
        "Explique comment une centrale hydroélectrique produit du courant, étape par étape.",
        "Et quels sont ses effets sur la rivière ?",
        "Écris une fonction Python qui fusionne deux listes triées, puis explique son coût.",
        "Raconte une courte histoire où un gardien de phare reçoit une lettre inattendue.",
        "Propose un menu végétarien pour quatre jours, avec la liste des courses.",
        "Un train part à 14 h 20 et roule 2 h 55 à 180 km/h. Quand arrive-t-il, et où en est-il après 100 minutes ?",
        "Compare les régimes politiques de la France et des États-Unis.",
        "Résume ce que nous avons dit depuis le début, sujet par sujet.",
        "Quels livres conseilles-tu pour comprendre l'histoire du XIXe siècle, et pourquoi ?",
        "Écris une lettre polie à un voisin dont le chien aboie la nuit.",
        "Explique la différence entre la température et la chaleur, avec trois exemples.",
        "Donne un plan de révision sur deux semaines pour un examen de biologie.",
        "Décris Venise à quelqu'un qui n'y est jamais allé.",
        "Quelles questions devrais-je poser avant de louer un appartement ?"),
    "talk-en": (
        "Explain how vaccines train the immune system, step by step.",
        "What changes when the virus mutates quickly?",
        "Write a Rust function that returns the longest common prefix of a list of strings, and explain it.",
        "Tell a short story about a clockmaker who finds a clock that runs backwards.",
        "Plan a five-day trip to Portugal for a family with two children.",
        "A tank loses 3% of its water each day and starts with 900 litres. How much is left after ten days?",
        "Compare electric cars and trains for a journey of 600 km.",
        "Summarise what we discussed so far, topic by topic.",
        "Which habits help someone learn a new language, and why?",
        "Write a polite email that asks a supplier for a late invoice.",
        "Explain the difference between weather and climate, with three examples.",
        "Give a training plan to run ten kilometres in eight weeks.",
        "Describe the sea at night to someone who has never seen it.",
        "What should I check before I buy a second-hand laptop?"),
}


def ask(address, path, **body):
    request = urllib.request.Request(address + path, json.dumps(body).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=300) as answer:
        return json.load(answer)


def conversation(address, questions):
    messages, text = [], ""
    for turn, question in enumerate(questions):
        messages.append({"role": "user", "content": question})
        prompt = ask(address, "/apply-template", messages=messages,
                     chat_template_kwargs={"enable_thinking": False})["prompt"]
        found = ask(address, "/completion", prompt=prompt, n_predict=ANSWER, temperature=WARMTH,
                    seed=SEED + turn, cache_prompt=True)
        messages.append({"role": "assistant", "content": found["content"]})
        text = prompt + found["content"]
        size = len(ask(address, "/tokenize", content=text, parse_special=True)["tokens"])
        print(turn, size, flush=True)
        if size >= ENOUGH:
            return text
    raise ValueError("the questions ran out before the text was long enough")


if __name__ == "__main__":
    place, folder = sys.argv[1], Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    for name, questions in QUESTIONS.items():
        (folder / f"{name}.txt").write_text(conversation(place, questions), "utf-8")
