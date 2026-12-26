import { Elysia } from 'elysia'

const app = new Elysia()
  .get('/', () => 'Halo dari Elysia')
  .listen(Number(process.env.PORT ?? 3000))

console.log(`Siap di http://localhost:${app.server?.port}`)
