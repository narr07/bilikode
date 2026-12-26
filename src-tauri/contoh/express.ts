import express from 'express'

const port = Number(process.env.PORT ?? 3000)
const app = express()
app.get('/', (_, res) => {
  res.send('Halo dari Express')
})
app.listen(port, () => console.log(`Siap di http://localhost:${port}`))
