import { defineHead } from 'void'

export const head = defineHead(() => ({
  title: 'How each port is checked',
  meta: [
    {
      name: 'description',
      content:
        'For every Rust Anything port: what was recorded, how the Rust version did on replay, what the checks caught and the commands to run it again.',
    },
  ],
}))
