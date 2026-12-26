const server = Bun.serve({
  port: Number(process.env.PORT ?? 3000),
  fetch: () => new Response('Halo dari Bun'),
})

console.log(`Siap di http://localhost:${server.port}`)
