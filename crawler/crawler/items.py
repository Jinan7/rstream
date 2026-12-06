# Define here the models for your scraped items
#
# See documentation in:
# https://docs.scrapy.org/en/latest/topics/items.html

from dataclasses import dataclass, field


@dataclass
class MovieItem:
    # define the fields for your item here like:
    # name: str | None = None
    title: str = field(default_factory=str)
    release_date: str = field(default_factory=str)
    duration: str = field(default_factory=str)
    rating: str = field(default_factory=str)
    genres: list[str] = field(default_factory=list)
    directors: list[str] = field(default_factory=list)
    writers: list[str] = field(default_factory=list)
    stars: list[str] = field(default_factory=list)
    summary: str = field(default_factory=str)
    banner_url: str = field(default_factory=str)
    image_urls: list[str] = field(default_factory=list)
    images: list[dict] = field(default_factory=str)



@dataclass
class MovieInfoItem:
    title: str = field(default_factory=str)
    release_date: str = field(default_factory=str)
    duration: str = field(default_factory=str)
    rating: str = field(default_factory=str)
    genres: list[str] = field(default_factory=list)
    directors: list[str] = field(default_factory=list)
    writers: list[str] = field(default_factory=list)
    stars: list[str] = field(default_factory=list)
    summary: str = field(default_factory=str)