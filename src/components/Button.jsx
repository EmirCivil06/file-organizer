/**
 * Görsel ve etiket içeren düğme. Diğer <button> özellikleri aynen aktarılır.
 *
 * @param {{ imageSrc: string, imageAlt?: string, imageLabel: string } & Omit<import("react").ComponentProps<"button">, "children">} props
 */
export default function ImageButton({
  imageSrc,
  imageAlt = "",
  imageLabel,
  type = "button",
  ...rest
}) {
  return (
    <button type={type} className="" {...rest}>
      <img src={imageSrc} alt={imageAlt} className="image-btn__img" />
      <span className="image-btn__label">{imageLabel}</span>
    </button>
  );
}