import type { ComponentProps } from 'react';
import { Button as UiButton } from '@/components/ui/button';

export type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost';

export interface ButtonProps
  extends Omit<ComponentProps<typeof UiButton>, 'variant'> {
  variant?: ButtonVariant;
}

const VARIANT_MAP = {
  primary: 'default',
  secondary: 'secondary',
  danger: 'destructive',
  ghost: 'ghost',
} as const;

export function Button({
  variant = 'primary',
  type = 'button',
  ...rest
}: ButtonProps) {
  return <UiButton variant={VARIANT_MAP[variant]} type={type} {...rest} />;
}
