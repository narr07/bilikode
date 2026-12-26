import { Hono } from 'hono'

const app = new Hono()
app.get('/', c => c.text('Halo dari Hono'))

export default { port: Number(process.env.PORT ?? 3000), fetch: app.fetch }
