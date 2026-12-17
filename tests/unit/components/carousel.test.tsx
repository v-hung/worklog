import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const emblaMock = vi.hoisted(() => {
  const api = {
    canScrollPrev: vi.fn(() => true),
    canScrollNext: vi.fn(() => true),
    on: vi.fn(),
    off: vi.fn(),
    scrollPrev: vi.fn(),
    scrollNext: vi.fn(),
  };
  const ref = vi.fn();
  const useEmblaCarousel = vi.fn(() => [ref, api] as const);
  return { api, ref, useEmblaCarousel };
});

vi.mock('embla-carousel-react', () => ({
  default: emblaMock.useEmblaCarousel,
}));

import {
  Carousel,
  CarouselContent,
  CarouselItem,
  CarouselNext,
  CarouselPrevious,
} from '@/components/ui/carousel';

function renderCarousel() {
  return render(
    <Carousel aria-label="Danh sách nhân sự">
      <CarouselContent>
        <CarouselItem>Nguyễn Văn A</CarouselItem>
        <CarouselItem>Trần Thị B</CarouselItem>
      </CarouselContent>
      <CarouselPrevious aria-label="Trang trước" />
      <CarouselNext aria-label="Trang sau" />
    </Carousel>,
  );
}

describe('carousel primitive', () => {
  beforeEach(() => {
    emblaMock.api.canScrollPrev.mockClear();
    emblaMock.api.canScrollNext.mockClear();
    emblaMock.api.on.mockClear();
    emblaMock.api.off.mockClear();
    emblaMock.api.scrollPrev.mockClear();
    emblaMock.api.scrollNext.mockClear();
    emblaMock.useEmblaCarousel.mockClear();
  });

  it('renders the shadcn slots and slide items without business or delete behavior', () => {
    const { container } = renderCarousel();

    const root = container.querySelector('[data-slot="carousel"]');
    const content = container.querySelector('[data-slot="carousel-content"]');
    const items = container.querySelectorAll('[data-slot="carousel-item"]');
    const previous = container.querySelector('[data-slot="carousel-previous"]');
    const next = container.querySelector('[data-slot="carousel-next"]');

    expect(root).toBeInTheDocument();
    expect(root).toHaveAttribute('role', 'region');
    expect(root).toHaveAttribute('aria-roledescription', 'carousel');
    expect(content).toBeInTheDocument();
    expect(previous).toBeInTheDocument();
    expect(next).toBeInTheDocument();
    expect(items).toHaveLength(2);
    expect(items[0]).toHaveAttribute('role', 'group');
    expect(items[0]).toHaveAttribute('aria-roledescription', 'slide');
    expect(within(content as HTMLElement).getByText('Nguyễn Văn A')).toBeInTheDocument();
    expect(within(content as HTMLElement).getByText('Trần Thị B')).toBeInTheDocument();

    const buttons = screen.getAllByRole('button');
    expect(buttons).toHaveLength(2);
    expect(buttons.map((button) => button.getAttribute('aria-label'))).toEqual([
      'Trang trước',
      'Trang sau',
    ]);
    expect(screen.queryByRole('button', { name: /xóa|delete|remove/i })).not.toBeInTheDocument();
  });

  it('exposes accessible names for prev/next buttons and supports focus and keyboard navigation', async () => {
    const user = userEvent.setup();
    renderCarousel();

    const previous = screen.getByRole('button', { name: 'Trang trước' });
    const next = screen.getByRole('button', { name: 'Trang sau' });
    await waitFor(() => expect(previous).toBeEnabled());
    await waitFor(() => expect(next).toBeEnabled());

    previous.focus();
    expect(previous).toHaveFocus();
    await user.tab();
    expect(next).toHaveFocus();
    await user.tab({ shift: true });
    expect(previous).toHaveFocus();

    await user.keyboard('{Enter}');
    expect(emblaMock.api.scrollPrev).toHaveBeenCalledTimes(1);

    await user.click(next);
    expect(emblaMock.api.scrollNext).toHaveBeenCalledTimes(1);

    await user.keyboard('{ArrowRight}');
    expect(emblaMock.api.scrollNext).toHaveBeenCalledTimes(2);

    await user.keyboard('{ArrowLeft}');
    expect(emblaMock.api.scrollPrev).toHaveBeenCalledTimes(2);
  });

  it('provides default accessible names when aria-label is not supplied', () => {
    render(
      <Carousel>
        <CarouselContent>
          <CarouselItem>Slide</CarouselItem>
        </CarouselContent>
        <CarouselPrevious />
        <CarouselNext />
      </Carousel>,
    );

    expect(screen.getByRole('button', { name: 'Previous slide' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Next slide' })).toBeInTheDocument();
  });
});
