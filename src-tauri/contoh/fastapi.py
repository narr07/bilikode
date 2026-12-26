import os

import uvicorn
from fastapi import FastAPI

app = FastAPI()


@app.get("/")
def beranda():
    return {"pesan": "Halo dari FastAPI"}


if __name__ == "__main__":
    uvicorn.run("main:app", host="127.0.0.1", port=int(os.environ.get("PORT", 8000)), reload=True)
