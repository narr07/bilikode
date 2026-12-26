import Fastify from 'fastify'

const app = Fastify()
app.get('/', () => 'Halo dari Fastify')

const port = Number(process.env.PORT ?? 3000)
await app.listen({ port })
console.log(`Siap di http://localhost:${port}`)
