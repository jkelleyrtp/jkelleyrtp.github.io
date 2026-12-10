import './style.css'

const app = document.querySelector('#app')

let count = 0

app.innerHTML = `
  <main>
    <h1>Hello, world!</h1>
    <p>Served by Vite.</p>
    <button id="counter" type="button">Clicked 0 times</button>
  </main>
`

const button = document.querySelector('#counter')
button.addEventListener('click', () => {
  count += 1
  button.textContent = `Clicked ${count} time${count === 1 ? '' : 's'}`
})
