import type { ComponentProps } from "react";

interface ImageButtonProps extends Omit<ComponentProps<"button">, "children"> {
  imageSrc: string;
  imageAlt?: string;
  imageLabel: string;
}

export default function ImageButton({
  imageSrc,
  imageAlt = "",
  imageLabel,
  type = "button",
  ...rest
}: ImageButtonProps) {
  return (
    <button type={type} className="" {...rest}>
      <img src={imageSrc} alt={imageAlt} className="image-btn__img" />
      <span className="image-btn__label">{imageLabel}</span>
    </button>
  );
}