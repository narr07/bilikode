import os

from flask import Flask

app = Flask(__name__)


@app.get("/")
def beranda():
    return "Halo dari Python"


if __name__ == "__main__":
    app.run(port=int(os.environ.get("PORT", 5000)), debug=True)
