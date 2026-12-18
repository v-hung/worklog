import { waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect } from 'vitest';

function parseIso(isoDate: string): Date {
  const [year, month, day] = isoDate.split('-').map(Number);
  return new Date(year, month - 1, day);
}

function monthIndex(date: Date): number {
  return date.getFullYear() * 12 + date.getMonth();
}

/** Opens a DatePicker trigger and clicks the given ISO date (YYYY-MM-DD) in the calendar. */
export async function pickDate(trigger: HTMLElement, isoDate: string): Promise<void> {
  await userEvent.click(trigger);
  const target = parseIso(isoDate);
  const dayKey = target.toLocaleDateString();

  for (let attempt = 0; attempt < 48; attempt++) {
    const dayButton = document.querySelector<HTMLElement>(`[data-day="${dayKey}"]`);
    if (dayButton) {
      await userEvent.click(dayButton);
      return;
    }
    // Index 15 always falls inside the displayed month, so it tells us which way to navigate.
    const sampleDay = document.querySelectorAll<HTMLElement>('[data-day]')[15];
    if (!sampleDay) {
      throw new Error(`Calendar is not open for ${isoDate}`);
    }
    const shownMonth = new Date(sampleDay.getAttribute('data-day') ?? '');
    const goNext = monthIndex(target) > monthIndex(shownMonth);
    const navButton = document.querySelector<HTMLButtonElement>(
      goNext ? '.rdp-button_next' : '.rdp-button_previous',
    );
    if (!navButton) {
      throw new Error(`Calendar navigation button not found for ${isoDate}`);
    }
    await userEvent.click(navButton);
  }
  throw new Error(`Could not find ${isoDate} in the calendar`);
}

/** Asserts the trigger shows the ISO date in the dd/MM/yyyy display format. */
export async function expectPickedDate(trigger: HTMLElement, isoDate: string): Promise<void> {
  const target = parseIso(isoDate);
  const pad = (value: number) => String(value).padStart(2, '0');
  const display = `${pad(target.getDate())}/${pad(target.getMonth() + 1)}/${target.getFullYear()}`;
  await waitFor(() => expect(trigger).toHaveTextContent(display));
}
